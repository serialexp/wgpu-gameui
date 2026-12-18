// @aeolun/forge-solid: Forge as SolidJS components.
// See docs/design/forge-web.md.

export {
  applyDensity,
  applyTheme,
  type Density,
  density,
  ForgePortal,
  setDensity,
  setTheme,
  setThemeRootElement,
  type ThemeBase,
  ThemeRoot,
  type ThemeRootProps,
  theme,
  themeBase,
  usePopupMount,
} from "./foundation/theme.tsx";
export { stopAtSurface } from "./foundation/surface.ts";
export { hyphenate, type SxStyle, type SxValue, sx } from "./foundation/sx.ts";
export {
  CONSOLE_ROW,
  Console,
  type ConsoleLevel,
  type ConsoleLine,
  type ConsoleProps,
  type ConsoleRow,
  consoleRows,
} from "./chrome/Console.tsx";
export { ContextMenu, type ContextMenuProps } from "./chrome/ContextMenu.tsx";
export { DockPanel, type DockPanelProps, type DockRow, type DockTab } from "./chrome/DockPanel.tsx";
export { MenuBar, type MenuBarMenu, type MenuBarProps } from "./chrome/MenuBar.tsx";
export { type MenuItem, MenuSheet, type MenuSheetProps } from "./chrome/MenuSheet.tsx";
export {
  isStatusZone,
  StatusBar,
  type StatusBarProps,
  type StatusToggle,
  type StatusZone,
} from "./chrome/StatusBar.tsx";
export {
  StatusDetail,
  type StatusDetailProps,
  type StatusDetailRow,
  type StatusStackPart,
} from "./chrome/StatusDetail.tsx";
export {
  dockFlow,
  nearestEdge,
  type RailEdge,
  type RailTool,
  ToolRail,
  type ToolRailProps,
} from "./chrome/ToolRail.tsx";
export { UNDO_ROW, UndoHistory, type UndoHistoryProps, type UndoStep } from "./chrome/UndoHistory.tsx";
export { FloatingWindow, type FloatingWindowProps } from "./windows/FloatingWindow.tsx";
export { type AssetGridProps, type AssetItem, AssetGrid, gridColumns } from "./data/AssetGrid.tsx";
export { AlertDialog, type AlertDialogProps } from "./dialogs/AlertDialog.tsx";
export { ConfirmDialog, type ConfirmDialogProps } from "./dialogs/ConfirmDialog.tsx";
export {
  FileDialog,
  type FileConfirm,
  type FileDialogProps,
  type FileFavourite,
  type FileListing,
  type FilePlace,
  fileGridColumns,
  GRID_ALL,
} from "./dialogs/FileDialog.tsx";
export {
  baseOf,
  capStyle,
  EntryIcon,
  type EntryIconProps,
  extOf,
  type FileEntry,
  FileGlyph,
  type FileGlyphProps,
  FolderGlyph,
  type FolderGlyphProps,
  fmtDate,
  fmtSize,
  isHidden,
  samePath,
} from "./dialogs/fileKit.tsx";
export {
  ProgressDialog,
  type ProgressDialogProps,
  type ProgressState,
  type ProgressStep,
} from "./dialogs/ProgressDialog.tsx";
export { PromptDialog, type PromptDialogProps } from "./dialogs/PromptDialog.tsx";
export {
  BAR_CANVAS_AT,
  type Bar,
  BarChart,
  type BarChartProps,
  type BarOverlay,
  type BarSeries,
  type Geo,
  layerBars,
  layerPoints,
} from "./data/BarChart.tsx";
export {
  DASH,
  HATCH,
  LINE,
  lineRuns,
  niceMax,
  reduceColumns,
  resolveColour,
  type SeriesLike,
  seriesColour,
  seriesFill,
  timeLong,
  timeTicks,
  useWidth,
  watchTheme,
} from "./data/chartKit.ts";
export { CountBubble, type CountBubbleProps } from "./data/CountBubble.tsx";
export { DRAG_EDGE, DRAG_SPEED, type DragItem, DragList, type DragListProps, dropSlot, edgeStep, moveTo } from "./data/DragList.tsx";
export { DropZone, type DropZoneProps } from "./data/DropZone.tsx";
export { LineChart, type LineChartProps, type LineSeries, LineSwatch } from "./data/LineChart.tsx";
export { type ListItem, ListView, type ListViewProps } from "./data/ListView.tsx";
export { MiniMeter, type MiniMeterProps } from "./data/MiniMeter.tsx";
export {
  createPointGrid,
  type PointGrid,
  SCATTER_CANVAS_AT,
  ScatterPlot,
  type ScatterPlotProps,
  type ScatterPoint,
} from "./data/ScatterPlot.tsx";
export { Table, type TableColumn, type TableProps, type TableRow } from "./data/Table.tsx";
export { hueOf, initials, Thumb, type ThumbProps } from "./data/Thumb.tsx";
export { Tree, type TreeNode, type TreeProps } from "./data/Tree.tsx";
export { allot, Waffle, type WaffleProps, type WaffleSegment } from "./data/Waffle.tsx";
export {
  createMeasuredOffsets,
  createOrderedRows,
  createRowHeight,
  createVirtualWindow,
  type MeasuredOffsets,
  rowAt,
  scrollParent,
  uniformOffsets,
  type VirtualHandle,
  type VirtualWindow,
} from "./foundation/virtual.ts";
export { Badge, type BadgeProps, type BadgeTone } from "./feedback/Badge.tsx";
export { Banner, type BannerProps, type BannerTone } from "./feedback/Banner.tsx";
export { BusyDots, type BusyDotsProps } from "./feedback/BusyDots.tsx";
export { EmptyState, type EmptyStateProps } from "./feedback/EmptyState.tsx";
export { Placeholder, type PlaceholderProps } from "./feedback/Placeholder.tsx";
export { Skeleton, type SkeletonProps } from "./feedback/Skeleton.tsx";
export { Spinner, type SpinnerProps } from "./feedback/Spinner.tsx";
export { StatusDot, type StatusDotProps, type StatusDotTone } from "./feedback/StatusDot.tsx";
export { StatusIcon, type StatusIconProps, type StatusTone } from "./feedback/StatusIcon.tsx";
export { AppBar, type AppBarAction, type AppBarProps } from "./mobile/AppBar.tsx";
export { ChipRail, type ChipRailItem, type ChipRailProps } from "./mobile/ChipRail.tsx";
export { Composer, type ComposerProps, fmtTokens } from "./mobile/Composer.tsx";
export { FormField, type FormFieldProps } from "./mobile/FormField.tsx";
export { ListRow, type ListRowProps } from "./mobile/ListRow.tsx";
export { ListSection, type ListSectionFold, type ListSectionProps } from "./mobile/ListSection.tsx";
export { QuotaRow, type QuotaRowProps, quotaHeat } from "./mobile/QuotaRow.tsx";
export { SaveBar, type SaveBarProps } from "./mobile/SaveBar.tsx";
export { SplitView, type SplitViewProps } from "./mobile/SplitView.tsx";
export { TabBar, type TabBarProps, type TabBarTab } from "./mobile/TabBar.tsx";
export { TouchSheet, type TouchSheetProps } from "./mobile/TouchSheet.tsx";
export { Toast, type ToastProps, type ToastTone } from "./feedback/Toast.tsx";
export { Tooltip, type TooltipProps, type TooltipSide } from "./feedback/Tooltip.tsx";
export { Button, type ButtonProps } from "./keys/Button.tsx";
export { FilterChip, type FilterChipProps } from "./keys/FilterChip.tsx";
export { Icon, type IconProps, type IconWeight, isIconName, renderGlyph } from "./keys/Icon.tsx";
export { IconKey, type IconKeyProps } from "./keys/IconKey.tsx";
export { Key, type KeyProps, type KeyTone, toneStyle } from "./keys/Key.tsx";
export { Keycap, type KeycapProps } from "./keys/Keycap.tsx";
export { SplitButton, type SplitButtonProps } from "./keys/SplitButton.tsx";
export { Toolbar, type ToolbarProps, type ToolbarTool } from "./keys/Toolbar.tsx";
export { Checkbox, type CheckboxProps } from "./forms/Checkbox.tsx";
export { ComboBox, type ComboBoxProps } from "./forms/ComboBox.tsx";
export { Dropdown, type DropdownOption, type DropdownProps, type NormalOption, normOption } from "./forms/Dropdown.tsx";
export { FieldLabel, type FieldLabelProps } from "./forms/FieldLabel.tsx";
export { NumberField, type NumberFieldProps } from "./forms/NumberField.tsx";
export { ProgressBar, type ProgressBarProps } from "./forms/ProgressBar.tsx";
export { Radio, type RadioOption, type RadioProps } from "./forms/Radio.tsx";
export { SearchField, type SearchFieldProps, type SearchScope } from "./forms/SearchField.tsx";
export { Slider, type SliderProps } from "./forms/Slider.tsx";
export { Switch, type SwitchProps } from "./forms/Switch.tsx";
export { TagInput, type TagInputProps } from "./forms/TagInput.tsx";
export { TextArea, type TextAreaProps } from "./forms/TextArea.tsx";
export { TextField, type TextFieldProps } from "./forms/TextField.tsx";
export { useDrag } from "./forms/useDrag.ts";
export { VectorField, type VectorFieldProps } from "./forms/VectorField.tsx";
export { FIELD_H, keepControlled, type WellOptions, wellStyle } from "./forms/wellStyle.ts";
export { ColorPicker, type ColorPickerProps, type Hsv, hsvHex } from "./editors/ColorPicker.tsx";
export { CurveEditor, type CurveEditorProps, type CurvePoint } from "./editors/CurveEditor.tsx";
export { GradientRamp, type GradientRampProps, type GradientStop } from "./editors/GradientRamp.tsx";
export { AudioPlayer, type AudioPlayerProps, VolGlyph } from "./media/AudioPlayer.tsx";
export { PlayButton, type PlayButtonProps } from "./media/PlayButton.tsx";
export { Scrubber, type ScrubberProps } from "./media/Scrubber.tsx";
export {
  fmtTime,
  type MediaApi,
  type MediaClock,
  type MediaOptions,
  type MediaState,
  useMedia,
} from "./media/useMedia.ts";
export { VideoPlayer, type VideoPlayerProps } from "./media/VideoPlayer.tsx";
export {
  type CodeCompletion,
  type CodeDiagnostic,
  CodeEditor,
  type CodeEditorProps,
} from "./code/CodeEditor.tsx";
export {
  type CodeLanguage,
  type CodeMark,
  type CodeMarkStyle,
  type CodeSquiggle,
  CodeView,
  type CodeViewProps,
  codeGutter,
  GUT,
  MARKS,
  paintTokens,
} from "./code/CodeView.tsx";
export { CodeDoc, type DocChange, EAGER_LINES } from "./code/codeDoc.ts";
export {
  KEYWORDS,
  LANG_LABEL,
  LINE_START,
  type LineState,
  type SyntaxCategory,
  type SyntaxToken,
  sameState,
  synColor,
  tokenize,
  tokenizeLine,
} from "./code/syntax.ts";
export { FileField, type FileFieldProps } from "./inspector/FileField.tsx";
export { Inspector, type InspectorProps } from "./inspector/Inspector.tsx";
export { PropertyGroup, type PropertyGroupProps } from "./inspector/PropertyGroup.tsx";
export { PropertyRow, type PropertyRowProps } from "./inspector/PropertyRow.tsx";
export {
  CommandPalette,
  type CommandPaletteProps,
  type PaletteCommand,
  paletteMatch,
} from "./palette/CommandPalette.tsx";
export { type HotkeyGroup, type HotkeyItem, HotkeySheet, type HotkeySheetProps } from "./palette/HotkeySheet.tsx";
export {
  SettingField,
  type SettingFieldProps,
  SettingList,
  type SettingListItem,
  type SettingListProps,
  SettingSection,
  type SettingSectionProps,
  SettingStatus,
  type SettingStatusProps,
} from "./settings/SettingList.tsx";
export {
  browseOpts,
  pathSegs,
  renderControl,
  type Setting,
  type SettingFsOptions,
  SettingRow,
  type SettingRowProps,
  SettingsHost,
  type SettingsHostValue,
  type SettingType,
  segsPath,
} from "./settings/SettingRow.tsx";
export {
  type SettingsPage,
  type SettingsPageContext,
  SettingsPanel,
  type SettingsPanelProps,
  type SettingsSection,
  type SettingsTab,
} from "./settings/SettingsPanel.tsx";
export { DockSection, type DockSectionProps } from "./sidebar/DockSection.tsx";
export { DockStack, type DockStackProps } from "./sidebar/DockStack.tsx";
export { Breadcrumb, type BreadcrumbProps } from "./layout/Breadcrumb.tsx";
export { type DocumentTab, DocumentTabs, type DocumentTabsProps } from "./layout/DocumentTabs.tsx";
export { type FocusRingHandlers, isActivate, type RingFit, ringStyle, useFocusRing } from "./layout/focus.ts";
export { Group, type GroupProps } from "./layout/Group.tsx";
export { Modal, type ModalProps } from "./layout/Modal.tsx";
export { Pager, type PagerCell, type PagerProps, pagerCells } from "./layout/Pager.tsx";
export { Panel, type PanelProps } from "./layout/Panel.tsx";
export { Popover, type PopoverProps } from "./layout/Popover.tsx";
export { ScrollArea, type ScrollAreaProps } from "./layout/ScrollArea.tsx";
export { type SegmentedTab, SegmentedTabs, type SegmentedTabsProps } from "./layout/SegmentedTabs.tsx";
export { Separator, type SeparatorProps } from "./layout/Separator.tsx";
export { Sheet, type SheetProps } from "./layout/Sheet.tsx";
export { type SpanTab, SpanTabs, type SpanTabsProps } from "./layout/SpanTabs.tsx";
export { Splitter, type SplitterProps } from "./layout/Splitter.tsx";
export {
  type PlacementOptions,
  type PlacementSide,
  useSheetPlacement,
} from "./layout/placement.ts";
export {
  HudBar,
  type HudBarProps,
  HudGlassStyle,
  HudKey,
  type HudKeyProps,
  HudSelect,
  type HudSelectOption,
  type HudSelectProps,
  HudSep,
  type HudSepProps,
  hudGlass,
} from "./viewport/HudBar.tsx";
export {
  MeasureLine,
  type MeasureLineProps,
  type ScreenPoint,
  SelectionMarquee,
  type SelectionMarqueeProps,
  type TransformMode,
  TransformReadout,
  type TransformReadoutProps,
  ViewportStats,
  type ViewportStatsProps,
  type ViewportStatsRow,
} from "./viewport/TransformReadout.tsx";
export { type Projected, project, ViewGizmo, type ViewGizmoProps } from "./viewport/ViewGizmo.tsx";
export {
  type GizmoHandle,
  type GizmoMode,
  type TransformEvent,
  TransformGizmo,
  type TransformGizmoProps,
} from "./viewport/TransformGizmo.tsx";
export { HoverRef, type HoverRefCard, type HoverRefMeter, type HoverRefProps } from "./hud/HoverRef.tsx";
export { ItemSlot, type ItemSlotItem, type ItemSlotProps, itemAbbrev, itemCount } from "./hud/ItemSlot.tsx";
export { StatBar, type StatBarProps, type StatBarTone } from "./hud/StatBar.tsx";
export {
  type MarkerPlacement,
  placeMarker,
  WorldMarker,
  type WorldMarkerProps,
  type WorldMarkerTone,
} from "./hud/WorldMarker.tsx";
export { Cursor, type CursorProps, ForgeCursors } from "./cursor/Cursor.tsx";
export {
  compatible,
  connectedPorts,
  FIELD_ROW,
  type GraphEdge,
  HEADER,
  layoutNode,
  NODE_W,
  type NodeGraph,
  type NodeLayout,
  type NodeRow,
  PAD_B,
  PAD_T,
  PORT_TYPES,
  portColor,
  REROUTE,
  ROW,
  rerouteType,
  typeReroutes,
  wirePath,
  wireReach,
} from "./graph/graphGeometry.ts";
export {
  GraphNode,
  type GraphNodeCategory,
  type GraphNodeData,
  type GraphNodeProps,
  type GraphPortData,
  type GraphPortStateFn,
} from "./graph/GraphNode.tsx";
export { GraphPort, type GraphPortProps, type GraphPortState, type GraphPortType } from "./graph/GraphPort.tsx";
export { GraphWire, type GraphWireProps, type GraphWireState } from "./graph/GraphWire.tsx";
export { type GraphView, NodeCanvas, type NodeCanvasProps } from "./graph/NodeCanvas.tsx";
export {
  type GraphNodeTemplate,
  matchPort,
  NodeSearch,
  type NodeSearchFrom,
  type NodeSearchProps,
  type PortMatch,
} from "./graph/NodeSearch.tsx";
export { FrameGraph, type FrameGraphProps, type FrameStats, frameStats } from "./profiler/FrameGraph.tsx";
export { fmtMs, frameTone, niceStep, type ProfTokens, readTokens, zoneSlot } from "./profiler/profKit.ts";
export {
  type DepthVisitor,
  depthRuns,
  type ProfThread,
  type ProfView,
  type ProfZone,
  ZoneTimeline,
  type ZoneTimelineProps,
} from "./profiler/ZoneTimeline.tsx";
export {
  Timeline,
  type TimelineKey,
  type TimelineMarker,
  type TimelineProps,
  type TimelineTrack,
  timecode,
} from "./timeline/Timeline.tsx";
export {
  CURSOR_GROUPS,
  CURSOR_INK,
  CURSORS,
  type CursorName,
  cursorCss,
  cursorHotspot,
  cursorSvg,
  cursorUrl,
} from "./cursor/cursors.ts";
