//! Retained hit geometry and topmost-first pointer dispatch.
//!
//! Immediate widgets cannot know whether a widget submitted later in the frame
//! will cover them. `InteractionScene` therefore resolves input against the
//! regions from the previous completed frame — the geometry the user actually
//! saw — while collecting the next frame's regions.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::{Affine2, InputState, Layer, LayerKind, layout::Rect};

/// Stable identity for an interactive widget within one UI surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WidgetId(pub u64);

impl WidgetId {
    /// An id made from `key`'s hash, the same for the same key from frame to
    /// frame: for elements with no id of their own, like the parts of a list
    /// row (`("transcript", scope, row_id, Part::Toggle)`). The key should
    /// include whatever tells two copies of the same view apart.
    pub fn hashed(key: &impl Hash) -> Self {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        Self(hasher.finish())
    }

    /// The id of the part of this widget named by `key` (a tab, a row's
    /// button): the same for the same widget and key from frame to frame, and
    /// no other widget's.
    pub fn child(self, key: &impl Hash) -> Self {
        Self::hashed(&(self.0, key))
    }
}

impl From<u64> for WidgetId {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

/// A local-space shape used for hit testing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HitShape {
    /// Axis-aligned rectangle in the widget's local coordinate system.
    Rect(Rect),
    /// Rounded rectangle in local coordinates.
    RoundedRect {
        /// Outer rectangle.
        rect: Rect,
        /// Corner radius in logical pixels.
        radius: f32,
    },
}

impl HitShape {
    fn bounds(self) -> Rect {
        match self {
            Self::Rect(rect) | Self::RoundedRect { rect, .. } => rect,
        }
    }

    fn contains(self, point: [f32; 2]) -> bool {
        let rect = self.bounds();
        if !rect.contains(point[0], point[1]) {
            return false;
        }
        let Self::RoundedRect { radius, .. } = self else {
            return true;
        };
        let radius = radius.max(0.0).min(rect.width.min(rect.height) * 0.5);
        if radius == 0.0 {
            return true;
        }
        let cx = point[0].clamp(rect.x + radius, rect.right() - radius);
        let cy = point[1].clamp(rect.y + radius, rect.bottom() - radius);
        let dx = point[0] - cx;
        let dy = point[1] - cy;
        dx * dx + dy * dy <= radius * radius
    }
}

/// Pointer participation policy for a hit region.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PointerPolicy {
    /// The region may become the topmost pointer target.
    #[default]
    Target,
    /// The region is visual/diagnostic only and pointer input passes through it.
    PassThrough,
}

/// Total ordering shared by retained hit regions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct OrderKey {
    /// Outer layer order (`0` is the base list; larger values are above it).
    pub layer: u32,
    /// Submission sequence within the layer. `0` is a layer's blocker (the
    /// disabled region keeping the pointer from the layers below), below
    /// everything drawn on it.
    pub sequence: u64,
}

/// Retained geometry and dispatch metadata for one interactive widget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitRegion {
    /// Stable widget identity.
    pub id: WidgetId,
    /// Local-space hit shape.
    pub shape: HitShape,
    /// Transform from local to world/screen coordinates.
    pub transform: Affine2,
    /// Effective world-space clip inherited when the widget was submitted.
    pub clip: Option<Rect>,
    /// Visual/input ordering key.
    pub order: OrderKey,
    /// Whether this region can receive input. A disabled region still takes
    /// part in hit testing, so it keeps the pointer from what lies under it,
    /// but its response stays idle.
    pub enabled: bool,
    /// Whether the region targets or passes through pointer input.
    pub pointer_policy: PointerPolicy,
}

impl HitRegion {
    fn local_point(self, world: [f32; 2]) -> Option<[f32; 2]> {
        if self
            .clip
            .is_some_and(|clip| !clip.contains(world[0], world[1]))
        {
            return None;
        }
        let inverse = self.transform.try_inverse()?;
        let local = inverse.transform_point(world);
        self.shape.contains(local).then_some(local)
    }

    /// Whether what shows of this region on screen is within `bounds`, give
    /// or take rounding.
    fn shows_within(&self, bounds: Rect) -> bool {
        let placed = self.transform.transform_rect_aabb(self.shape.bounds());
        let shown = match self.clip {
            Some(clip) => placed.intersection(clip),
            None => Some(placed),
        };
        shown.is_none_or(|shown| bounds.contains_rect(shown, 0.5))
    }
}

/// Per-frame interaction result for a widget.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Response {
    /// Stable identity of the widget, when this is not an idle result.
    pub id: Option<WidgetId>,
    /// Local allocation/hit bounds retained for this widget.
    pub rect: Rect,
    /// True when this response was resolved from geometry presented in the
    /// previous frame. False on a widget's first registered frame, allowing
    /// compatibility wrappers to retain immediate behavior while warming up.
    pub resolved: bool,
    /// Pointer is over this widget and it won topmost dispatch.
    pub hovered: bool,
    /// Primary pointer button is held by this widget.
    pub pressed: bool,
    /// Primary pointer press began on this widget this frame.
    pub clicked: bool,
    /// Primary pointer button was released for this widget this frame.
    pub released: bool,
    /// This widget owns a held pointer gesture.
    pub held: bool,
    /// Double-click edge targeted this widget.
    pub double_clicked: bool,
    /// Pointer position in the widget's local coordinate system.
    pub local_pos: Option<[f32; 2]>,
    /// Wheel delta targeted at this widget.
    pub scroll_delta: f32,
}

impl Response {
    /// An inert response for `id` and its current local bounds.
    pub fn idle(id: WidgetId, rect: Rect) -> Self {
        Self {
            id: Some(id),
            rect,
            ..Self::default()
        }
    }

    /// This response as a widget drawn with `input` may act on it: with no
    /// pointer state when `input` is
    /// [consumed](InputState::mouse_consumed).
    ///
    /// The scene answers from the previous frame's layout, so a modal or
    /// popup that opens this frame has no blocker in it yet, and the widget
    /// under it would still win for that one frame. The layer stack's
    /// verdict arrives as the consumed flag on the widget's input; a
    /// clickable that resolves through the scene passes its response through
    /// here to honour it, as the immediate path does. Identity, bounds and
    /// `resolved` are kept.
    pub fn for_input(self, input: &InputState) -> Self {
        if !input.mouse_consumed {
            return self;
        }
        Self {
            id: self.id,
            rect: self.rect,
            resolved: self.resolved,
            ..Self::default()
        }
    }
}

/// The area a modal's blocker covers: farther than any screen reaches.
const EVERYWHERE: Rect = Rect {
    x: -1.0e9,
    y: -1.0e9,
    width: 2.0e9,
    height: 2.0e9,
};

/// The id of `layer`'s [`block`](InteractionScene::block)er: a range of its
/// own, apart from `UiContext`'s automatic ids and its tree's.
fn blocker_id(layer: u32) -> WidgetId {
    WidgetId(0xB10C_0000_0000_0000 | u64::from(layer))
}

/// The id of the `ordinal`th area opened in a frame, in a range of its own like
/// [`blocker_id`]'s. Only [`InteractionScene::winner`] and
/// [`InteractionScene::candidates`] show it.
fn area_id(ordinal: usize) -> WidgetId {
    WidgetId(0xA2EA_0000_0000_0000 | ordinal as u64)
}

/// What a widget covers while it is drawn: its own region, and everything
/// registered until it closed (its keys, its rows, the widgets inside it).
#[derive(Clone, Copy, Debug)]
struct Area {
    region: HitRegion,
    /// The last sequence registered before the area closed.
    last: u64,
}

impl Area {
    /// Whether something registered at `order` is part of this area.
    fn holds(&self, order: OrderKey) -> bool {
        let first = self.region.order;
        order.layer == first.layer && (first.sequence..=self.last).contains(&order.sequence)
    }

    /// Whether `region` is drawn exactly where this area was.
    fn same_place(&self, region: &HitRegion) -> bool {
        self.region.shape == region.shape
            && self.region.transform == region.transform
            && self.region.order.layer == region.order.layer
    }
}

/// Where a [`Sensor::pointer_over`](crate::Sensor::pointer_over) question was
/// asked.
#[derive(Clone, Copy, Debug)]
struct Probe {
    rect: Rect,
    transform: Affine2,
    order: OrderKey,
}

/// Previous/current retained interaction geometry for one UI surface.
#[derive(Debug, Default)]
pub struct InteractionScene {
    previous: Vec<HitRegion>,
    current: Vec<HitRegion>,
    /// The areas of the previous frame and of this one, in opening order.
    previous_areas: Vec<Area>,
    current_areas: Vec<Area>,
    /// The areas of `current_areas` still being drawn, innermost last.
    open_areas: Vec<usize>,
    /// The areas of `previous_areas` under the pointer.
    areas_under_pointer: Vec<usize>,
    /// The questions asked with [`pointer_over`](Self::pointer_over) in the
    /// previous frame and in this one, in asking order. Apart from the areas,
    /// so asking one more doesn't change which area is which.
    previous_probes: Vec<Probe>,
    current_probes: Vec<Probe>,
    /// The previous frame's targets under the pointer, topmost first.
    targets_under_pointer: Vec<HitRegion>,
    /// Where the topmost target under the pointer is, disabled or not.
    top: Option<OrderKey>,
    /// Where the region that took the press being held (or let go of this
    /// frame) is.
    pressed: Option<OrderKey>,
    /// The ids in `current`, so registering doesn't scan it.
    registered: HashSet<WidgetId>,
    responses: HashMap<WidgetId, Response>,
    candidates: Vec<WidgetId>,
    winner: Option<WidgetId>,
    capture: Option<WidgetId>,
    duplicate_ids: HashSet<WidgetId>,
    next_sequence: u64,
}

impl InteractionScene {
    /// Create an empty scene. The first frame only registers geometry; input can
    /// target it from the following frame onward.
    pub fn new() -> Self {
        Self::default()
    }

    /// Resolve this frame's input against the previous completed scene and begin
    /// collecting replacement geometry.
    pub fn begin_frame(&mut self, input: &InputState) {
        self.current.clear();
        self.registered.clear();
        self.responses.clear();
        self.candidates.clear();
        self.duplicate_ids.clear();
        self.next_sequence = 0;
        self.current_areas.clear();
        self.open_areas.clear();
        self.areas_under_pointer.clear();
        self.current_probes.clear();
        self.targets_under_pointer.clear();

        let world = [input.mouse_x, input.mouse_y];
        self.areas_under_pointer.extend(
            self.previous_areas
                .iter()
                .enumerate()
                .filter(|(_, area)| area.region.local_point(world).is_some())
                .map(|(index, _)| index),
        );
        let mut hits: Vec<(OrderKey, usize, HitRegion, [f32; 2])> = self
            .previous
            .iter()
            .copied()
            .chain(
                self.areas_under_pointer
                    .iter()
                    .map(|&index| self.previous_areas[index].region),
            )
            .enumerate()
            .filter_map(|(index, region)| {
                region
                    .local_point(world)
                    .map(|local| (region.order, index, region, local))
            })
            .collect();
        hits.sort_by_key(|(order, index, _, _)| (*order, *index));
        hits.reverse();
        self.candidates
            .extend(hits.iter().map(|(_, _, region, _)| region.id));

        // The topmost target takes the pointer; a disabled one takes it from
        // everything below and keeps it.
        self.targets_under_pointer.extend(
            hits.iter()
                .map(|(_, _, region, _)| *region)
                .filter(|region| region.pointer_policy == PointerPolicy::Target),
        );
        let top = self.targets_under_pointer.first();
        self.top = top.map(|region| region.order);
        self.winner = top.filter(|region| region.enabled).map(|region| region.id);

        if input.mouse_clicked {
            self.capture = self.winner;
        }
        self.pressed = self.capture.and_then(|id| {
            self.previous
                .iter()
                .chain(self.previous_areas.iter().map(|area| &area.region))
                .find(|region| region.id == id)
                .map(|region| region.order)
        });
        let owner = self.capture.or(self.winner);

        for region in &self.previous {
            if !region.enabled {
                self.responses.insert(
                    region.id,
                    Response {
                        resolved: true,
                        ..Response::idle(region.id, region.shape.bounds())
                    },
                );
                continue;
            }
            let local = region.local_point(world);
            let is_hover = self.winner == Some(region.id) && local.is_some();
            let owns_pointer = owner == Some(region.id);
            self.responses.insert(
                region.id,
                Response {
                    id: Some(region.id),
                    rect: region.shape.bounds(),
                    resolved: true,
                    hovered: is_hover,
                    pressed: owns_pointer && input.mouse_down,
                    clicked: self.capture == Some(region.id) && input.mouse_clicked,
                    released: self.capture == Some(region.id) && input.mouse_released,
                    held: owns_pointer && input.mouse_held,
                    double_clicked: is_hover && input.mouse_double_clicked,
                    local_pos: if owns_pointer || is_hover {
                        local
                    } else {
                        None
                    },
                    scroll_delta: if is_hover && !input.scroll_consumed {
                        input.scroll_delta
                    } else {
                        0.0
                    },
                },
            );
        }

        if input.mouse_released || (!input.mouse_down && !input.mouse_clicked) {
            self.capture = None;
        }
    }

    /// Register current geometry and return the response resolved from the
    /// previous presented geometry carrying the same stable ID.
    #[allow(clippy::too_many_arguments)]
    pub fn register(
        &mut self,
        id: WidgetId,
        shape: HitShape,
        transform: Affine2,
        clip: Option<Rect>,
        layer: u32,
        enabled: bool,
        pointer_policy: PointerPolicy,
    ) -> Response {
        if !self.registered.insert(id) {
            self.duplicate_ids.insert(id);
        }
        let response = self
            .responses
            .get(&id)
            .copied()
            .unwrap_or_else(|| Response::idle(id, shape.bounds()));
        self.next_sequence += 1;
        self.current.push(HitRegion {
            id,
            shape,
            transform,
            clip,
            order: OrderKey {
                layer,
                sequence: self.next_sequence,
            },
            enabled,
            pointer_policy,
        });
        response
    }

    /// Open the area a widget is about to be drawn in, and answer whether the
    /// widget must leave the pointer alone (`pointer`, on screen). For a
    /// widget that tests the pointer itself, inside `shape`: everything
    /// registered until [`end_area`](Self::end_area) is part of it, so its
    /// own keys and rows never count as covering it.
    ///
    /// It must when the pointer is over `shape` and, in the previous frame,
    /// something drawn after the area had the pointer, or the area wasn't
    /// under the pointer at all (new, moved there, or clipped away): like any
    /// element, it takes no input before the user has seen it. A press that
    /// began in the area stays its own until let go.
    ///
    /// As a [`PointerPolicy::Target`] the area keeps the pointer from what
    /// was drawn before it; [`PointerPolicy::PassThrough`] doesn't.
    pub(crate) fn begin_area(
        &mut self,
        shape: HitShape,
        transform: Affine2,
        clip: Option<Rect>,
        layer: u32,
        pointer_policy: PointerPolicy,
        pointer: [f32; 2],
    ) -> bool {
        let ordinal = self.current_areas.len();
        self.next_sequence += 1;
        let region = HitRegion {
            id: area_id(ordinal),
            shape,
            transform,
            clip,
            order: OrderKey {
                layer,
                sequence: self.next_sequence,
            },
            enabled: true,
            pointer_policy,
        };
        self.current_areas.push(Area {
            region,
            last: self.next_sequence,
        });
        self.open_areas.push(ordinal);
        self.is_covered(ordinal, &region, pointer)
    }

    /// Close the innermost open area.
    pub(crate) fn end_area(&mut self) {
        if let Some(index) = self.open_areas.pop() {
            self.current_areas[index].last = self.next_sequence;
        }
    }

    /// Whether the area opened `ordinal`th, now at `region`, must leave the
    /// pointer alone (see [`begin_area`](Self::begin_area)).
    fn is_covered(&self, ordinal: usize, region: &HitRegion, pointer: [f32; 2]) -> bool {
        // The clip is left out on purpose: the widget doesn't know it, and
        // must not take the pointer where it is clipped away.
        let over = region
            .transform
            .try_inverse()
            .is_some_and(|inverse| region.shape.contains(inverse.transform_point(pointer)));
        if !over {
            return false;
        }
        // The same area last frame. Areas have no ids: one that stayed put is
        // found by its place, also when others came or went before it; one
        // that moved, by its turn.
        let by_turn = self.previous_areas.get(ordinal);
        let was = by_turn
            .filter(|area| area.same_place(region))
            .or_else(|| {
                self.areas_under_pointer
                    .iter()
                    .filter(|&&index| self.previous_areas[index].same_place(region))
                    .min_by_key(|&&index| index.abs_diff(ordinal))
                    .map(|&index| &self.previous_areas[index])
            })
            .or(by_turn);
        let Some(was) = was else {
            return true;
        };
        if self.pressed.is_some_and(|order| was.holds(order)) {
            return false;
        }
        if was.region.local_point(pointer).is_none() {
            return true;
        }
        let end = OrderKey {
            layer: was.region.order.layer,
            sequence: was.last,
        };
        self.top.is_some_and(|top| top > end)
    }

    /// Whether the pointer (`pointer`, on screen) is over `rect`, with
    /// nothing in its way: see
    /// [`Sensor::pointer_over`](crate::Sensor::pointer_over).
    pub(crate) fn pointer_over(
        &mut self,
        rect: Rect,
        transform: Affine2,
        layer: u32,
        pointer: [f32; 2],
    ) -> bool {
        let ordinal = self.current_probes.len();
        self.next_sequence += 1;
        self.current_probes.push(Probe {
            rect,
            transform,
            order: OrderKey {
                layer,
                sequence: self.next_sequence,
            },
        });
        let over = transform.try_inverse().is_some_and(|inverse| {
            let [x, y] = inverse.transform_point(pointer);
            rect.contains(x, y)
        });
        if !over || self.targets_under_pointer.is_empty() {
            return over;
        }
        // The same question last frame, found by its place. Without it there
        // is no telling what was drawn over it.
        let Some(was) = self
            .previous_probes
            .iter()
            .enumerate()
            .filter(|(_, was)| {
                was.rect == rect && was.transform == transform && was.order.layer == layer
            })
            .min_by_key(|(index, _)| index.abs_diff(ordinal))
            .map(|(_, was)| was.order)
        else {
            return true;
        };
        let bounds = transform.transform_rect_aabb(rect);
        self.targets_under_pointer
            .iter()
            .take_while(|region| region.order > was)
            .all(|region| region.order.sequence != 0 && region.shows_within(bounds))
    }

    /// Keep the pointer on layer `index` of the frame's
    /// [`LayerStack`](crate::LayerStack) from everything below it, over `area`
    /// or everywhere for `None`. [`end_frame`](Self::end_frame) does this for
    /// the layers it is given, by their kind; this is for a host with rules of
    /// its own about which modal counts, which then ends the frame with `&[]`.
    pub fn block_below(&mut self, index: usize, area: Option<Rect>) {
        self.block(crate::sense::scene_layer(Some(index)), area);
    }

    /// Keep the pointer on `layer` from every layer below it: over `area`,
    /// or everywhere for `None` (a modal). The blocker is a disabled region
    /// under everything drawn on `layer` itself, whenever that is drawn, so
    /// the layer's own widgets still take the pointer. Blocking a layer
    /// again in the same frame changes nothing.
    fn block(&mut self, layer: u32, area: Option<Rect>) {
        let id = blocker_id(layer);
        if !self.registered.insert(id) {
            return;
        }
        self.current.push(HitRegion {
            id,
            shape: HitShape::Rect(area.unwrap_or(EVERYWHERE)),
            transform: Affine2::IDENTITY,
            clip: None,
            order: OrderKey { layer, sequence: 0 },
            enabled: false,
            pointer_policy: PointerPolicy::Target,
        });
    }

    /// Complete collection and retain this frame's regions for next-frame
    /// input. `layers` are the frame's [`LayerStack`](crate::LayerStack)
    /// layers ([`LayerStack::layers`](crate::LayerStack::layers), or `&[]`
    /// for a single list), and each keeps the pointer from what is under it
    /// the way [`LayerStack::input_for_layer`](crate::LayerStack::input_for_layer)
    /// routes input: a modal from every layer below it, a popup only over its
    /// rect, and a tooltip from none. That holds from the next frame, which
    /// answers from this one's geometry; until then a layer's verdict reaches
    /// widgets as [`InputState::mouse_consumed`], which they honour through
    /// [`Response::for_input`].
    pub fn end_frame(&mut self, layers: &[Layer]) {
        for (index, layer) in layers.iter().enumerate() {
            let scene_layer = crate::sense::scene_layer(Some(index));
            match layer.kind {
                LayerKind::Modal => self.block(scene_layer, None),
                LayerKind::Popup => self.block(scene_layer, Some(layer.rect)),
                LayerKind::Tooltip => {}
            }
        }
        std::mem::swap(&mut self.previous, &mut self.current);
        std::mem::swap(&mut self.previous_areas, &mut self.current_areas);
        std::mem::swap(&mut self.previous_probes, &mut self.current_probes);
        self.current_probes.clear();
        self.current.clear();
        self.current_areas.clear();
        self.open_areas.clear();
        self.registered.clear();
    }

    /// Whether `id` was registered in the frame being collected.
    pub fn is_registered(&self, id: WidgetId) -> bool {
        self.registered.contains(&id)
    }

    /// IDs under the pointer, topmost first, including pass-through regions
    /// and the areas of widgets that test the pointer themselves (see
    /// [`DrawContext::area`](crate::DrawContext::area)), whose ids are the
    /// scene's own.
    pub fn candidates(&self) -> &[WidgetId] {
        &self.candidates
    }

    /// Topmost target region under the pointer this frame, unless that
    /// region is disabled.
    pub fn winner(&self) -> Option<WidgetId> {
        self.winner
    }

    /// Duplicate stable IDs registered while collecting the current frame.
    pub fn duplicate_ids(&self) -> impl Iterator<Item = WidgetId> + '_ {
        self.duplicate_ids.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(scene: &mut InteractionScene, id: u64, rect: Rect, layer: u32) -> Response {
        scene.register(
            WidgetId(id),
            HitShape::Rect(rect),
            Affine2::IDENTITY,
            None,
            layer,
            true,
            PointerPolicy::Target,
        )
    }

    #[test]
    fn later_region_wins_on_the_next_frame() {
        let mut scene = InteractionScene::new();
        scene.begin_frame(&InputState::default());
        region(&mut scene, 1, Rect::new(0.0, 0.0, 20.0, 20.0), 0);
        region(&mut scene, 2, Rect::new(0.0, 0.0, 20.0, 20.0), 0);
        scene.end_frame(&[]);

        let input = InputState {
            mouse_x: 5.0,
            mouse_y: 5.0,
            mouse_clicked: true,
            mouse_down: true,
            ..InputState::default()
        };
        scene.begin_frame(&input);
        assert!(!region(&mut scene, 1, Rect::new(0.0, 0.0, 20.0, 20.0), 0).clicked);
        assert!(region(&mut scene, 2, Rect::new(0.0, 0.0, 20.0, 20.0), 0).clicked);
        assert_eq!(scene.candidates(), &[WidgetId(2), WidgetId(1)]);
    }

    #[test]
    fn clip_and_rotation_use_the_presented_local_shape() {
        let mut scene = InteractionScene::new();
        scene.begin_frame(&InputState::default());
        scene.register(
            WidgetId(7),
            HitShape::Rect(Rect::new(0.0, 0.0, 10.0, 10.0)),
            Affine2::translation(20.0, 20.0)
                .compose(&Affine2::rotation(std::f32::consts::FRAC_PI_4)),
            Some(Rect::new(15.0, 15.0, 20.0, 20.0)),
            0,
            true,
            PointerPolicy::Target,
        );
        scene.end_frame(&[]);

        scene.begin_frame(&InputState {
            mouse_x: 20.0,
            mouse_y: 22.0,
            ..Default::default()
        });
        assert_eq!(scene.winner(), Some(WidgetId(7)));
        scene.begin_frame(&InputState {
            mouse_x: 40.0,
            mouse_y: 40.0,
            ..Default::default()
        });
        assert_eq!(scene.winner(), None);
    }

    #[test]
    fn singular_transform_is_not_hittable() {
        let mut scene = InteractionScene::new();
        scene.begin_frame(&InputState::default());
        scene.register(
            WidgetId(1),
            HitShape::Rect(Rect::new(0.0, 0.0, 10.0, 10.0)),
            Affine2::scale(0.0, 1.0),
            None,
            0,
            true,
            PointerPolicy::Target,
        );
        scene.end_frame(&[]);
        scene.begin_frame(&InputState::default());
        assert_eq!(scene.winner(), None);
    }

    #[test]
    fn higher_layer_wins_and_pass_through_does_not_block() {
        let mut scene = InteractionScene::new();
        scene.begin_frame(&InputState::default());
        region(&mut scene, 1, Rect::new(0.0, 0.0, 10.0, 10.0), 0);
        scene.register(
            WidgetId(2),
            HitShape::Rect(Rect::new(0.0, 0.0, 10.0, 10.0)),
            Affine2::IDENTITY,
            None,
            2,
            true,
            PointerPolicy::PassThrough,
        );
        region(&mut scene, 3, Rect::new(0.0, 0.0, 10.0, 10.0), 1);
        scene.end_frame(&[]);
        scene.begin_frame(&InputState {
            mouse_x: 2.0,
            mouse_y: 2.0,
            ..Default::default()
        });
        assert_eq!(scene.candidates(), &[WidgetId(2), WidgetId(3), WidgetId(1)]);
        assert_eq!(scene.winner(), Some(WidgetId(3)));
    }

    #[test]
    fn pointer_capture_survives_leaving_until_release() {
        let mut scene = InteractionScene::new();
        scene.begin_frame(&InputState::default());
        region(&mut scene, 9, Rect::new(0.0, 0.0, 10.0, 10.0), 0);
        scene.end_frame(&[]);

        scene.begin_frame(&InputState {
            mouse_x: 2.0,
            mouse_y: 2.0,
            mouse_clicked: true,
            mouse_down: true,
            ..Default::default()
        });
        assert!(region(&mut scene, 9, Rect::new(0.0, 0.0, 10.0, 10.0), 0).clicked);
        scene.end_frame(&[]);

        scene.begin_frame(&InputState {
            mouse_x: 30.0,
            mouse_y: 30.0,
            mouse_down: true,
            mouse_held: true,
            ..Default::default()
        });
        let held = region(&mut scene, 9, Rect::new(0.0, 0.0, 10.0, 10.0), 0);
        assert!(held.pressed && held.held);
        assert!(!held.hovered);
        scene.end_frame(&[]);

        scene.begin_frame(&InputState {
            mouse_x: 30.0,
            mouse_y: 30.0,
            mouse_released: true,
            ..Default::default()
        });
        assert!(region(&mut scene, 9, Rect::new(0.0, 0.0, 10.0, 10.0), 0).released);
    }

    fn region_enabled(
        scene: &mut InteractionScene,
        id: u64,
        rect: Rect,
        enabled: bool,
    ) -> Response {
        scene.register(
            WidgetId(id),
            HitShape::Rect(rect),
            Affine2::IDENTITY,
            None,
            0,
            enabled,
            PointerPolicy::Target,
        )
    }

    #[test]
    fn a_disabled_region_keeps_the_pointer_from_what_is_under_it() {
        let rect = Rect::new(0.0, 0.0, 10.0, 10.0);
        let mut scene = InteractionScene::new();
        scene.begin_frame(&InputState::default());
        region_enabled(&mut scene, 1, rect, true);
        region_enabled(&mut scene, 2, rect, false);
        scene.end_frame(&[]);

        scene.begin_frame(&InputState {
            mouse_x: 2.0,
            mouse_y: 2.0,
            mouse_clicked: true,
            mouse_down: true,
            scroll_delta: 1.0,
            ..Default::default()
        });
        let under = region_enabled(&mut scene, 1, rect, true);
        let over = region_enabled(&mut scene, 2, rect, false);
        assert_eq!(
            under,
            Response {
                resolved: true,
                ..Response::idle(WidgetId(1), rect)
            }
        );
        assert_eq!(
            over,
            Response {
                resolved: true,
                ..Response::idle(WidgetId(2), rect)
            }
        );
        assert_eq!(scene.winner(), None);
        assert_eq!(scene.candidates(), &[WidgetId(2), WidgetId(1)]);
    }

    #[test]
    fn a_held_region_that_becomes_disabled_hears_nothing_more() {
        let rect = Rect::new(0.0, 0.0, 10.0, 10.0);
        let mut scene = InteractionScene::new();
        scene.begin_frame(&InputState::default());
        region_enabled(&mut scene, 9, rect, true);
        scene.end_frame(&[]);

        let press = InputState {
            mouse_x: 2.0,
            mouse_y: 2.0,
            mouse_clicked: true,
            mouse_down: true,
            ..Default::default()
        };
        scene.begin_frame(&press);
        assert!(region_enabled(&mut scene, 9, rect, false).clicked);
        scene.end_frame(&[]);

        scene.begin_frame(&InputState {
            mouse_x: 2.0,
            mouse_y: 2.0,
            mouse_released: true,
            ..Default::default()
        });
        let released = region_enabled(&mut scene, 9, rect, false);
        assert!(!released.released && !released.hovered);
    }

    #[test]
    fn duplicate_ids_are_reported() {
        let mut scene = InteractionScene::new();
        scene.begin_frame(&InputState::default());
        region(&mut scene, 4, Rect::new(0.0, 0.0, 1.0, 1.0), 0);
        region(&mut scene, 4, Rect::new(2.0, 2.0, 1.0, 1.0), 0);
        assert_eq!(scene.duplicate_ids().collect::<Vec<_>>(), vec![WidgetId(4)]);
    }
}
