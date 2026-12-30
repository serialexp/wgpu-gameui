//! The timeline's and the media players' sections.

use super::*;

/// The passive viewport overlays, each over a stand-in scene: the transform
/// readout, the selection marquee, the measure line and the stats panel.
/// A cutscene's tracks: a door (summed up), its lights, a camera.
#[cfg(feature = "phosphor-icons")]
pub(super) fn timeline_tracks(theme: &Theme) -> Vec<Track> {
    let ease = Keyframe::new;
    let linear = |t| Keyframe::new(t).interp(Interp::Linear);
    let hold = |t| Keyframe::new(t).interp(Interp::Hold);
    vec![
        Track::group(1, "Door").color(theme.accent),
        Track::new(2, "Position")
            .depth(1)
            .color(theme.axis_x)
            .keys([ease(0), linear(12), hold(24), ease(48), ease(72)]),
        Track::new(3, "Rotation")
            .depth(1)
            .color(theme.axis_y)
            .keys([ease(12), ease(36), ease(60), ease(84)]),
        Track::new(4, "Creak")
            .depth(1)
            .muted(true)
            .keys([ease(30), ease(62)]),
        Track::group(5, "Lights"),
        Track::new(6, "Lamp A · intensity")
            .depth(1)
            .locked(true)
            .keys([ease(0), ease(40), ease(80)]),
        Track::new(7, "Lamp B · colour")
            .depth(1)
            .keys([hold(20), ease(50), ease(90)]),
        Track::new(8, "Camera").keys([linear(0), linear(96)]),
    ]
}

/// The Forge Timeline: a dock-sized dope sheet in its states, each cell
/// replaying its pointer frames into a scratch list and drawing the last.
#[cfg(feature = "phosphor-icons")]
pub(super) fn timeline_section(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
) {
    flow.section(
        list,
        Category::Timeline,
        "Timeline",
        "range, markers, selection, playback, drag, marquee",
    );
    let s = StyleResolver::new(theme);
    let strip = 4.0 + 19.0 + Pressable::new().travel_px(&s) + 4.0;
    // The narrow cells' label column.
    const NARROW: f32 = 120.0;
    // Where frame `t` of row `row` sits, at `ppf` px a frame, no scroll.
    let key = |r: Rect, header: f32, row: usize, t: u32, ppf: f32| {
        (
            r.x + header + 10.0 + (t as f32 + 0.5) * ppf,
            r.y + strip + 24.0 + row as f32 * 20.0 + 10.0,
        )
    };
    let pointer = |(x, y): (f32, f32)| InputState {
        mouse_x: x,
        mouse_y: y,
        ..InputState::default()
    };
    let pressed = |at| InputState {
        mouse_down: true,
        mouse_clicked: true,
        ..pointer(at)
    };
    let held = |at| InputState {
        mouse_down: true,
        ..pointer(at)
    };
    let dock = |list: &mut DrawList, r: Rect| {
        list.paint_quad_background(
            r,
            s.dock().body.background,
            wgpu_gameui::CornerRadii::uniform(0.0),
        );
    };
    let draw = |list: &mut DrawList,
                focus: &mut FocusState,
                r: Rect,
                timeline: Timeline,
                tracks: &mut Vec<Track>,
                markers: &mut Vec<Marker>,
                state: &mut TimelineState,
                frames: &[InputState]| {
        dock(list, r);
        let mut drag = DragCapture::new();
        let (last, earlier) = frames.split_last().expect("one frame");
        for input in earlier {
            let mut scratch = DrawList::new();
            focus.begin_frame(input);
            timeline.draw(
                r,
                tracks,
                markers,
                state,
                &mut drag,
                &mut DrawContext::new(&mut scratch, focus, theme, input, W as f32, 600.0),
            );
            focus.end_frame(None);
        }
        focus.begin_frame(last);
        timeline.draw(
            r,
            tracks,
            markers,
            state,
            &mut drag,
            &mut DrawContext::new(list, focus, theme, last, W as f32, 600.0),
        );
        focus.end_frame(None);
        focus.blur();
    };
    let markers = || vec![Marker::new(40, "door opens"), Marker::new(72, "lights up")];

    {
        let r = flow.cell(
            list,
            "Range, markers, selection, hovered track",
            760.0,
            236.0,
        );
        let mut tracks = timeline_tracks(theme);
        let mut marks = markers();
        let mut state = TimelineState::new();
        state.range = Some([12, 96]);
        state.frame = 52;
        state.marker_selected = Some(1);
        state.selection = [KeyRef::new(2, 48), KeyRef::new(3, 36)]
            .into_iter()
            .collect();
        let hover = pointer((r.x + 60.0, key(r, 176.0, 2, 0, 6.0).1));
        let timeline = Timeline::new(1).length(120);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[hover],
        );
    }
    {
        let r = flow.cell(
            list,
            "Playing · 1.5 px/frame · Lights collapsed · loop off",
            760.0,
            176.0,
        );
        let mut tracks = timeline_tracks(theme);
        let mut marks = markers();
        let mut state = TimelineState::new();
        state.zoom = 1.5;
        state.frame = 130;
        state.playing = true;
        state.looping = false;
        state.collapsed.insert(5);
        let timeline = Timeline::new(2).length(240);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[InputState::default()],
        );
    }
    {
        let r = flow.cell(list, "Dragging two keys +6 frames", 368.0, 150.0);
        let mut tracks = timeline_tracks(theme);
        let mut marks = Vec::new();
        let mut state = TimelineState::new();
        state.zoom = 9.0;
        state.frame = 8;
        state.selection = [KeyRef::new(3, 12)].into_iter().collect();
        let from = key(r, NARROW, 1, 12, 9.0);
        let mut shift = pressed(from);
        shift.shift_pressed = true;
        let to = (from.0 + 6.0 * 9.0, from.1);
        let timeline = Timeline::new(3).length(120).header_width(NARROW);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[shift, held(to)],
        );
    }
    {
        let r = flow.cell(list, "Marquee across the door's tracks", 368.0, 150.0);
        let mut tracks = timeline_tracks(theme);
        let mut marks = Vec::new();
        let mut state = TimelineState::new();
        state.zoom = 9.0;
        let from = key(r, NARROW, 1, 9, 9.0);
        let to = key(r, NARROW, 3, 27, 9.0);
        let timeline = Timeline::new(4).length(120).header_width(NARROW);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[pressed((from.0, from.1 - 6.0)), held((to.0, to.1 + 6.0))],
        );
    }
    {
        let r = flow.cell(list, "Renaming a new marker (M)", 368.0, 110.0);
        let mut tracks = vec![Track::new(8, "Camera").keys([Keyframe::new(0), Keyframe::new(30)])];
        let mut marks = markers();
        let mut state = TimelineState::new();
        state.zoom = 9.0;
        state.frame = 8;
        let corner = (r.x + 20.0, r.y + strip + 8.0);
        let mut m = InputState::default();
        m.keys.key_event(Key::Char('M'), true);
        let timeline = Timeline::new(5).length(120).header_width(NARROW);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[pressed(corner), pointer(corner), m, InputState::default()],
        );
    }
    {
        let r = flow.cell(list, "Read-only · 24 px/frame", 368.0, 110.0);
        let mut tracks = vec![
            Track::new(8, "Camera").keys([
                Keyframe::new(2).interp(Interp::Linear),
                Keyframe::new(5).interp(Interp::Hold),
                Keyframe::new(9),
            ]),
            Track::new(9, "Focus")
                .locked(true)
                .keys([Keyframe::new(4), Keyframe::new(7)]),
        ];
        let mut marks = vec![Marker::new(6, "cut")];
        let mut state = TimelineState::new();
        state.zoom = 24.0;
        state.frame = 3;
        state.range = Some([1, 8]);
        let timeline = Timeline::new(6)
            .length(24)
            .header_width(NARROW)
            .editable(false)
            .markers_editable(false)
            .range_editable(false);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[InputState::default()],
        );
    }
    {
        let r = flow.cell(list, "No tracks", 368.0, 140.0);
        let mut state = TimelineState::new();
        let timeline = Timeline::new(7).length(120).header_width(NARROW);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut state,
            &[InputState::default()],
        );
    }
}

/// A made-up 16:9 picture as a YUV sprite: a dusk sky over dark ground, so
/// the player's fitting and colour show.
#[cfg(feature = "phosphor-icons")]
pub(super) fn gallery_picture(ui: &mut UiRenderer) -> wgpu_gameui::Picture {
    use wgpu_gameui::{YuvColour, YuvPlanes};
    const PW: u32 = 320;
    const PH: u32 = 180;
    let (cw, ch) = (PW / 2, PH / 2);
    let horizon = PH * 2 / 3;
    let y: Vec<u8> = (0..PH)
        .flat_map(|row| {
            let luma = if row < horizon {
                40 + (row * 120 / horizon) as u8
            } else {
                30
            };
            std::iter::repeat_n(luma, PW as usize)
        })
        .collect();
    // Blue above fading to orange at the horizon; neutral below.
    let chroma = |sky: fn(u32) -> u8| -> Vec<u8> {
        (0..ch)
            .flat_map(|row| {
                let code = if row * 2 < horizon { sky(row * 2) } else { 128 };
                std::iter::repeat_n(code, cw as usize)
            })
            .collect()
    };
    let u = chroma(|row| (170 - row * 70 / 120) as u8);
    let v = chroma(|row| (110 + row * 60 / 120) as u8);
    let sprite = ui
        .create_yuv_sprite(
            "gallery-video",
            PW,
            PH,
            YuvPlanes::packed(PW, y, u, v),
            YuvColour::assumed_for(PW, PH),
        )
        .expect("make the video picture");
    wgpu_gameui::Picture {
        sprite,
        width: PW,
        height: PH,
    }
}

/// A media source standing still, for the gallery's media widgets.
#[cfg(feature = "phosphor-icons")]
pub(super) struct StillSource {
    state: wgpu_gameui::PlayState,
    time: f32,
    muted: bool,
    volume: f32,
    error: Option<&'static str>,
    picture: Option<wgpu_gameui::Picture>,
}

#[cfg(feature = "phosphor-icons")]
impl StillSource {
    pub(super) fn new(
        state: wgpu_gameui::PlayState,
        picture: Option<wgpu_gameui::Picture>,
    ) -> Self {
        Self {
            state,
            time: 83.0,
            muted: false,
            volume: 0.7,
            error: None,
            picture,
        }
    }
}

#[cfg(feature = "phosphor-icons")]
impl wgpu_gameui::MediaSource for StillSource {
    fn state(&self) -> wgpu_gameui::PlayState {
        self.state
    }
    fn time(&self) -> std::time::Duration {
        std::time::Duration::from_secs_f32(self.time)
    }
    fn length(&self) -> Option<std::time::Duration> {
        Some(std::time::Duration::from_secs(214))
    }
    fn buffered(&self) -> Option<std::time::Duration> {
        Some(std::time::Duration::from_secs(120))
    }
    fn volume(&self) -> f32 {
        self.volume
    }
    fn muted(&self) -> bool {
        self.muted
    }
    fn speed(&self) -> f64 {
        1.0
    }
    fn error(&self) -> Option<String> {
        self.error.map(str::to_owned)
    }
    fn picture(&self) -> Option<wgpu_gameui::Picture> {
        self.picture
    }
    fn next_change(&self) -> Option<std::time::Duration> {
        None
    }
    fn play(&mut self) {}
    fn pause(&mut self) {}
    fn seek(&mut self, _: std::time::Duration) {}
    fn set_volume(&mut self, _: f32) {}
    fn set_muted(&mut self, _: bool) {}
    fn set_speed(&mut self, _: f64) {}
}

/// Scrubber, PlayButton and VideoPlayer.
#[cfg(feature = "phosphor-icons")]
pub(super) fn media_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    picture: wgpu_gameui::Picture,
) {
    use wgpu_gameui::{PlayButton, PlayState, Scrubber, VideoPlayer, VideoPlayerState};
    let input = InputState::default();
    let s = StyleResolver::new(theme);

    flow.section(
        list,
        Category::Media,
        "Scrubber",
        "played over buffered / hovered / volume / bare / disabled",
    );
    let percent = |v: f32| format!("{}%", (v * 100.0).round());
    let scrubbers = [
        (
            "Played, buffered",
            Scrubber::new(214.0).buffered(140.0),
            83.0,
            None,
        ),
        (
            "Hovered",
            Scrubber::new(214.0).buffered(140.0),
            83.0,
            Some((0.75, 0.5)),
        ),
        ("Volume", Scrubber::new(1.0).format(&percent), 0.6, None),
        ("Bare meter", Scrubber::new(1.0).knob(false), 0.4, None),
        ("Disabled", Scrubber::new(214.0).enabled(false), 83.0, None),
    ];
    for (label, scrubber, value, pointer) in scrubbers {
        let r = flow.cell(list, label, 180.0, 40.0);
        let track = Rect::new(r.x + 8.0, r.y + 22.0, r.width - 16.0, 12.0);
        let input = match pointer {
            Some((fx, fy)) => InputState {
                mouse_x: track.x + track.width * fx,
                mouse_y: track.y + track.height * fy,
                ..InputState::default()
            },
            None => InputState::default(),
        };
        let mut capture = DragCapture::new();
        let mut ctx = DrawContext::new(list, focus, theme, &input, W as f32, 600.0);
        scrubber.draw(value, 1, &mut capture, track, &mut ctx);
    }

    flow.section(
        list,
        Category::Media,
        "PlayButton",
        "paused / playing / loading / ended / error / progress",
    );
    let buttons = [
        ("Paused", PlayButton::new(PlayState::Paused)),
        ("Playing", PlayButton::new(PlayState::Playing)),
        ("Loading", PlayButton::new(PlayState::Loading).phase(0.2)),
        ("Ended", PlayButton::new(PlayState::Ended)),
        ("Error", PlayButton::new(PlayState::Error)),
        (
            "Progress",
            PlayButton::new(PlayState::Playing).progress(0.4),
        ),
        ("Large", PlayButton::new(PlayState::Paused).size(40.0)),
    ];
    for (label, button) in buttons {
        let [w, h] = button.outer_size(&s);
        let r = flow.cell(list, label, w.max(56.0), h);
        let mut ctx = DrawContext::new(list, focus, theme, &input, W as f32, 600.0);
        button.draw(Rect::new(r.x, r.y, w, h), &mut ctx);
    }

    flow.section(
        list,
        Category::Media,
        "VideoPlayer",
        "playing with a title / before its picture / can't play",
    );
    let width = 340.0;
    let mut quiet = StillSource::new(PlayState::Paused, None);
    quiet.muted = true;
    let players: [(&str, VideoPlayer, StillSource); 3] = [
        (
            "Playing",
            VideoPlayer::new(500).title("dusk-timelapse.mp4"),
            StillSource::new(PlayState::Playing, Some(picture)),
        ),
        ("Before its picture, muted", VideoPlayer::new(510), quiet),
        (
            "Can't play",
            VideoPlayer::new(520),
            StillSource {
                error: Some("10-bit H.264 isn't supported"),
                ..StillSource::new(PlayState::Error, None)
            },
        ),
    ];
    for (label, player, mut source) in players {
        let height = player.height_for(width, 16.0 / 9.0, &s);
        let r = flow.cell(list, label, width, height);
        let mut state = VideoPlayerState::new();
        let mut ctx = DrawContext::new(list, focus, theme, &input, W as f32, 600.0);
        player.draw(&mut source, &mut state, r, &mut ctx);
    }
}
