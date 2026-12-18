/* Forge Design System — component props, generated from the compiled bundle (components/bundle.js).
   Every exported function is listed with the props its source destructures, typed from their defaults.
   The authored, commented types sit beside each source: components/<group>/<Comp>.d.ts. */
import * as React from "react";

/** From components/chrome/Console.jsx. */
export interface ConsoleProps {
  lines?: any[]; // default []
  onClear?: (...args: any[]) => void;
  collapse?: boolean; // default true
  defaultLevels?: Record<string, any>; // default {
  debug?: any;
  info?: any;
  warn?: any;
  error?: any;
  height?: any;
}
export declare function Console(props: ConsoleProps): React.JSX.Element;

/** From components/chrome/ContextMenu.jsx. */
export interface ContextMenuProps {
  x?: number; // default 0
  y?: number; // default 0
  items?: any;
  onSelect?: (...args: any[]) => void;
  onClose?: (...args: any[]) => void;
  bounds?: any;
}
export declare function ContextMenu(props: ContextMenuProps): React.JSX.Element;

/** From components/chrome/DockPanel.jsx. */
export interface DockPanelProps {
  tabs?: any[]; // default []
  value?: any;
  onTab?: (...args: any[]) => void;
  rows?: any;
  children?: React.ReactNode;
  width?: any;
  height?: any;
  onMaximize?: (...args: any[]) => void;
  onClose?: (...args: any[]) => void;
  style?: React.CSSProperties;
  onTabDragStart?: (...args: any[]) => void;
  draggingTab?: any;
  dropSlot?: any; // default null
  dropTarget?: boolean; // default false
  dropRefused?: any; // default null
  emptyHint?: string; // default "Drag a tab here"
  dockRef?: any;
  tabGap?: any;
  tabInset?: any;
  tabPadding?: any;
}
export declare function DockPanel(props: DockPanelProps): React.JSX.Element;

/** From components/chrome/MenuBar.jsx. */
export interface MenuBarProps {
  brand?: string; // default "FORGE"
  menus?: any[]; // default []
  document?: any;
  dirty?: boolean; // default false
  onSelect?: (...args: any[]) => void;
}
export declare function MenuBar(props: MenuBarProps): React.JSX.Element;

/** From components/chrome/MenuSheet.jsx. */
export interface MenuSheetProps {
  items?: any[]; // default []
  onSelect?: (...args: any[]) => void;
  minWidth?: number; // default 218
  title?: any;
  style?: React.CSSProperties;
  sheetRef?: any;
}
export declare function MenuSheet(props: MenuSheetProps): React.JSX.Element;

/** From components/chrome/StatusBar.jsx. */
export interface StatusBarProps {
  toggles?: any[]; // default []
  onToggle?: (...args: any[]) => void;
  zones?: any[]; // default []
  right?: any[]; // default []
}
export declare function StatusBar(props: StatusBarProps): React.JSX.Element;

/** From components/chrome/StatusDetail.jsx. */
export interface StatusDetailProps {
  title?: any;
  meta?: any;
  stack?: any;
  total?: any;
  rows?: any[]; // default []
  spark?: any;
  budget?: any;
  sparkUnit?: string; // default ""
  footer?: any;
  width?: number; // default 240
}
export declare function StatusDetail(props: StatusDetailProps): React.JSX.Element;

/** From components/chrome/ToolRail.jsx. */
export interface ToolRailProps {
  tools?: any[]; // default []
  value?: any;
  onChange?: (...args: any[]) => void;
  toggles?: Record<string, any>; // default {}
  onToggle?: (...args: any[]) => void;
  edge?: string; // default "left"
  onEdgeChange?: (...args: any[]) => void;
  grip?: boolean; // default true
  style?: React.CSSProperties;
}
export declare function ToolRail(props: ToolRailProps): React.JSX.Element;

/** From components/chrome/UndoHistory.jsx. */
export interface UndoHistoryProps {
  steps?: any[]; // default []
  index?: any; // default steps.length
  savedAt?: any; // default null
  onJump?: (...args: any[]) => void;
  onClear?: (...args: any[]) => void;
  base?: string; // default "Opened"
  baseGlyph?: string; // default "folder-open"
  now?: any;
  height?: any;
}
export declare function UndoHistory(props: UndoHistoryProps): React.JSX.Element;

/** From components/code/CodeEditor.jsx. */
export interface CodeEditorProps {
  value?: any;
  defaultValue?: string; // default ""
  onChange?: (...args: any[]) => void;
  language?: string; // default "plain"
  diagnostics?: any[]; // default []
  completions?: any[]; // default []
  tabSize?: number; // default 4
  readOnly?: boolean; // default false
  placeholder?: any;
  height?: number; // default 260
  status?: boolean; // default true
  autoClose?: boolean; // default true
  style?: React.CSSProperties;
}
export declare function CodeEditor(props: CodeEditorProps): React.JSX.Element;

/** From components/code/CodeView.jsx. */
export declare const GUT: any;

/** From components/code/CodeView.jsx. */
export declare const MARKS: any;

/** From components/code/CodeView.jsx. */
export interface CodeViewProps {
  code?: string; // default ""
  language?: string; // default "plain"
  start?: number; // default 1
  numbers?: boolean; // default true
  wrap?: boolean; // default false
  marks?: Record<string, any>; // default {}
  current?: any;
  size?: string; // default "dense"
  height?: any;
  maxHeight?: any;
  style?: React.CSSProperties;
}
export declare function CodeView(props: CodeViewProps): React.JSX.Element;

/** From components/code/syntax.js. */
export declare const LANG_LABEL: any;

/** From components/code/syntax.js. */
export declare const KEYWORDS: any;

/** From components/cursor/Cursor.jsx. */
export interface CursorProps {
  name?: string; // default "default"
  x?: number; // default 0
  y?: number; // default 0
  colour?: any;
  label?: any;
  scale?: number; // default 1
  style?: React.CSSProperties;
}
export declare function Cursor(props: CursorProps): React.JSX.Element;

/** From components/cursor/Cursor.jsx. */
export declare const ForgeCursors: any;

/** From components/cursor/cursors.js. */
export declare const CURSOR_INK: any;

/** From components/cursor/cursors.js. */
export declare const CURSOR_GROUPS: any;

/** From components/cursor/cursors.js. */
export declare const CURSORS: any;

/** From components/data/AssetGrid.jsx. */
export interface AssetGridProps {
  items?: any[]; // default []
  selected?: any;
  onSelect?: (...args: any[]) => void;
  min?: number; // default 82
}
export declare function AssetGrid(props: AssetGridProps): React.JSX.Element;

/** From components/data/BarChart.jsx. */
export interface BarChartProps {
  bars?: any[]; // default []
  series?: any[]; // default []
  format?: (...args: any[]) => any; // default v => String(Math.round(v))
  height?: number; // default 190
  hovered?: any;
  onHover?: (...args: any[]) => void;
  legend?: boolean; // default true
  referenceLabel?: string; // default "cap (estimated)"
  emptyLabel?: string; // default "No usage in this range"
  zeroLabel?: string; // default "No usage in any bucket"
  maxBarWidth?: number; // default 56
  overlay?: any;
}
export declare function BarChart(props: BarChartProps): React.JSX.Element;

/** From components/data/CountBubble.jsx. */
export interface CountBubbleProps {
  count?: any;
}
export declare function CountBubble(props: CountBubbleProps): React.JSX.Element;

/** From components/data/DragList.jsx. */
export interface DragListProps {
  items?: any[]; // default []
  onChange?: (...args: any[]) => void;
}
export declare function DragList(props: DragListProps): React.JSX.Element;

/** From components/data/DropZone.jsx. */
export interface DropZoneProps {
  active?: boolean; // default false
  children?: React.ReactNode;
  width?: number; // default 124
  height?: number; // default 78
}
export declare function DropZone(props: DropZoneProps): React.JSX.Element;

/** From components/data/LineChart.jsx. */
export interface LineChartProps {
  x?: any;
  series?: any[]; // default []
  labels?: any;
  longLabels?: any;
  xFormat?: (...args: any[]) => any; // default v => String(v)
  format?: (...args: any[]) => any; // default v => String(Math.round(v))
  height?: number; // default 190
  hovered?: any;
  onHover?: (...args: any[]) => void;
  legend?: boolean; // default true
  referenceY?: any;
  referenceLabel?: string; // default "limit"
  time?: boolean; // default false
  current?: any;
  emptyLabel?: string; // default "No data in this range"
  zeroLabel?: string; // default "All values are zero"
}
export declare function LineChart(props: LineChartProps): React.JSX.Element;

/** From components/data/LineChart.jsx. */
export interface LineSwatchProps {
  colour?: any;
  dashed?: any;
  dot?: any;
}
export declare function LineSwatch(props: LineSwatchProps): React.JSX.Element;

/** From components/data/ListView.jsx. */
export interface ListViewProps {
  items?: any[]; // default []
  selected?: any;
  onSelect?: (...args: any[]) => void;
  onOpen?: (...args: any[]) => void;
  onExpand?: (...args: any[]) => void;
  highlight?: string; // default ""
  twoLine?: boolean; // default false
  empty?: string; // default "Nothing here"
  focused?: any;
  style?: React.CSSProperties;
}
export declare function ListView(props: ListViewProps): React.JSX.Element;

/** From components/data/MiniMeter.jsx. */
export interface MiniMeterProps {
  value?: number; // default 0
  warnAt?: number; // default 0.8
  width?: number; // default 30
  label?: boolean; // default true
}
export declare function MiniMeter(props: MiniMeterProps): React.JSX.Element;

/** From components/data/ScatterPlot.jsx. */
export interface ScatterPlotProps {
  points?: any[]; // default []
  reference_y?: any;
  referenceY?: any;
  referenceLabel?: string; // default "median"
  colour?: string; // default "oklch(0.68 0.1 200)"
  height?: number; // default 110
  format?: (...args: any[]) => any; // default v => String(v)
  xLabels?: any;
  minPoints?: number; // default 3
  emptyLabel?: string; // default "Not enough readings yet"
  emptyHint?: any;
  flaggedLabel?: string; // default "excluded from fit"
}
export declare function ScatterPlot(props: ScatterPlotProps): React.JSX.Element;

/** From components/data/Table.jsx. */
export interface TableProps {
  columns?: any[]; // default []
  rows?: any[]; // default []
  sort?: any;
  onSort?: (...args: any[]) => void;
  selected?: any;
  onSelect?: (...args: any[]) => void;
  render?: any;
  hovered?: any;
  onHover?: (...args: any[]) => void;
}
export declare function Table(props: TableProps): React.JSX.Element;

/** From components/data/Thumb.jsx. */
export interface ThumbProps {
  src?: any;
  fill?: any;
  color?: any;
  name?: any;
  glyph?: any;
  slot?: boolean; // default false
  size?: number; // default 14
  round?: boolean; // default false
  selected?: boolean; // default false
  title?: any;
  fit?: string; // default "cover"
}
export declare function Thumb(props: ThumbProps): React.JSX.Element;

/** From components/data/Tree.jsx. */
export interface TreeProps {
  nodes?: any[]; // default []
  selected?: any;
  onSelect?: (...args: any[]) => void;
  defaultOpen?: Record<string, any>; // default {}
  visibility?: boolean; // default true
}
export declare function Tree(props: TreeProps): React.JSX.Element;

/** From components/data/Waffle.jsx. */
export interface WaffleProps {
  segments?: any[]; // default []
  total?: any;
  cells?: number; // default 100
  columns?: number; // default 10
  cell?: number; // default 12
  gap?: number; // default 2
  legend?: boolean; // default true
  format?: any;
  hovered?: any;
  onHover?: (...args: any[]) => void;
}
export declare function Waffle(props: WaffleProps): React.JSX.Element;

/** From components/data/chartKit.js. */
export declare const HATCH: any;

/** From components/data/chartKit.js. */
export declare const LINE: any;

/** From components/data/chartKit.js. */
export declare const DASH: any;

/** From components/dialogs/AlertDialog.jsx. */
export interface AlertDialogProps {
  open?: boolean; // default true
  title?: any;
  children?: React.ReactNode;
  detail?: any;
  tone?: string; // default "info"
  okLabel?: string; // default "OK"
  onClose?: (...args: any[]) => void;
  width?: number; // default 320
  inline?: any;
  autoFocus?: any;
}
export declare function AlertDialog(props: AlertDialogProps): React.JSX.Element;

/** From components/dialogs/ConfirmDialog.jsx. */
export interface ConfirmDialogProps {
  open?: boolean; // default true
  title?: any;
  children?: React.ReactNode;
  tone?: any;
  confirmLabel?: string; // default "OK"
  cancelLabel?: string; // default "Cancel"
  altLabel?: any;
  destructive?: boolean; // default false
  onConfirm?: (...args: any[]) => void;
  onCancel?: (...args: any[]) => void;
  onAlt?: (...args: any[]) => void;
  dontAskLabel?: any;
  width?: number; // default 340
  inline?: any;
  autoFocus?: any;
}
export declare function ConfirmDialog(props: ConfirmDialogProps): React.JSX.Element;

/** From components/dialogs/FileDialog.jsx. */
export interface FileDialogProps {
  mode?: string; // default "open"
  title?: any;
  fs?: (...args: any[]) => any; // default () => []
  initialPath?: any[]; // default []
  rootLabel?: string; // default "~"
  places?: any[]; // default []
  favourites?: any[]; // default []
  recent?: any;
  accept?: any;
  defaultName?: string; // default ""
  saveExt?: any;
  initialView?: string; // default "list"
  onConfirm?: (...args: any[]) => void;
  onCancel?: (...args: any[]) => void;
  onCreateFolder?: (...args: any[]) => void;
  onFavouritesChange?: (...args: any[]) => void;
  width?: number; // default 820
  height?: number; // default 520
  inline?: boolean; // default false
  now?: any;
  autoFocus?: boolean; // default true
}
export declare function FileDialog(props: FileDialogProps): React.JSX.Element;

/** From components/dialogs/ProgressDialog.jsx. */
export interface ProgressDialogProps {
  open?: boolean; // default true
  title?: any;
  state?: string; // default "running"
  steps?: any[]; // default []
  progress?: any;
  status?: any;
  startedAt?: any;
  eta?: any;
  log?: any[]; // default []
  defaultLogOpen?: boolean; // default false
  summary?: any;
  onCancel?: (...args: any[]) => void;
  onBackground?: (...args: any[]) => void;
  onClose?: (...args: any[]) => void;
  onRetry?: (...args: any[]) => void;
  onShowLog?: (...args: any[]) => void;
  closeLabel?: string; // default "Close"
  width?: number; // default 400
  maxBody?: number; // default 220
  layout?: string; // default "list"
  inline?: any;
  autoFocus?: any;
}
export declare function ProgressDialog(props: ProgressDialogProps): React.JSX.Element;

/** From components/dialogs/PromptDialog.jsx. */
export interface PromptDialogProps {
  open?: boolean; // default true
  title?: any;
  children?: React.ReactNode;
  description?: any;
  hint?: any;
  label?: any;
  defaultValue?: string; // default ""
  placeholder?: any;
  mono?: boolean; // default false
  validate?: any;
  required?: boolean; // default true
  okLabel?: string; // default "OK"
  cancelLabel?: string; // default "Cancel"
  onSubmit?: (...args: any[]) => void;
  onCancel?: (...args: any[]) => void;
  width?: number; // default 340
  inline?: any;
  autoFocus?: any;
}
export declare function PromptDialog(props: PromptDialogProps): React.JSX.Element;

/** From components/dialogs/fileKit.jsx. */
export interface FolderGlyphProps {
  size?: number; // default 14
  on?: any;
}
export declare function FolderGlyph(props: FolderGlyphProps): React.JSX.Element;

/** From components/dialogs/fileKit.jsx. */
export interface FileGlyphProps {
  size?: number; // default 14
  ext?: string; // default ""
  on?: any;
}
export declare function FileGlyph(props: FileGlyphProps): React.JSX.Element;

/** From components/dialogs/fileKit.jsx. */
export interface EntryIconProps {
  e?: any;
  size?: number; // default 14
  on?: any;
}
export declare function EntryIcon(props: EntryIconProps): React.JSX.Element;

/** From components/editors/ColorPicker.jsx. */
export interface ColorPickerProps {
  value?: Record<string, any>; // default {
  onChange?: (...args: any[]) => void;
}
export declare function ColorPicker(props: ColorPickerProps): React.JSX.Element;

/** From components/editors/CurveEditor.jsx. */
export interface CurveEditorProps {
  points?: any[]; // default []
  onChange?: (...args: any[]) => void;
  height?: number; // default 150
}
export declare function CurveEditor(props: CurveEditorProps): React.JSX.Element;

/** From components/editors/GradientRamp.jsx. */
export interface GradientRampProps {
  stops?: any[]; // default []
  onChange?: (...args: any[]) => void;
  selected?: any;
  onSelect?: (...args: any[]) => void;
}
export declare function GradientRamp(props: GradientRampProps): React.JSX.Element;

/** From components/feedback/Badge.jsx. */
export interface BadgeProps {
  tone?: string; // default "draft"
  hue?: any;
  caps?: any;
  icon?: any;
  children?: React.ReactNode;
  title?: any;
}
export declare function Badge(props: BadgeProps): React.JSX.Element;

/** From components/feedback/Banner.jsx. */
export interface BannerProps {
  tone?: string; // default "info"
  children?: React.ReactNode;
}
export declare function Banner(props: BannerProps): React.JSX.Element;

/** From components/feedback/BusyDots.jsx. */
export declare function BusyDots(...args: any[]): any;

/** From components/feedback/EmptyState.jsx. */
export interface EmptyStateProps {
  glyph?: string; // default "tray"
  title?: any;
  hint?: any;
  action?: any;
  onAction?: (...args: any[]) => void;
  height?: number; // default 142
}
export declare function EmptyState(props: EmptyStateProps): React.JSX.Element;

/** From components/feedback/Placeholder.jsx. */
export interface PlaceholderProps {
  kind?: string; // default "image"
  label?: any;
  width?: string; // default "100%"
  height?: any;
  lines?: number; // default 3
  ratio?: string; // default "16 / 9"
  round?: boolean; // default false
}
export declare function Placeholder(props: PlaceholderProps): React.JSX.Element;

/** From components/feedback/Skeleton.jsx. */
export interface SkeletonProps {
  lines?: any[]; // default ["90%", "70%", "48%"]
}
export declare function Skeleton(props: SkeletonProps): React.JSX.Element;

/** From components/feedback/Spinner.jsx. */
export interface SpinnerProps {
  size?: number; // default 16
}
export declare function Spinner(props: SpinnerProps): React.JSX.Element;

/** From components/feedback/StatusDot.jsx. */
export interface StatusDotProps {
  tone?: string; // default "idle"
  size?: number; // default 7
  pulse?: any;
  title?: any;
}
export declare function StatusDot(props: StatusDotProps): React.JSX.Element;

/** From components/feedback/StatusIcon.jsx. */
export interface StatusIconProps {
  tone?: string; // default "info"
  size?: number; // default 22
  glyph?: any;
  title?: any;
}
export declare function StatusIcon(props: StatusIconProps): React.JSX.Element;

/** From components/feedback/Toast.jsx. */
export interface ToastProps {
  title?: any;
  body?: any;
  tone?: string; // default "info"
  onClose?: (...args: any[]) => void;
}
export declare function Toast(props: ToastProps): React.JSX.Element;

/** From components/feedback/Tooltip.jsx. */
export interface TooltipProps {
  label?: any;
  shortcut?: any;
  side?: string; // default "top"
  pinned?: boolean; // default false
  children?: React.ReactNode;
}
export declare function Tooltip(props: TooltipProps): React.JSX.Element;

/** From components/forms/Checkbox.jsx. */
export interface CheckboxProps {
  checked?: boolean; // default false
  mixed?: boolean; // default false
  label?: any;
  onChange?: (...args: any[]) => void;
  disabled?: any;
}
export declare function Checkbox(props: CheckboxProps): React.JSX.Element;

/** From components/forms/ComboBox.jsx. */
export interface ComboBoxProps {
  options?: any[]; // default []
  value?: string; // default ""
  onChange?: (...args: any[]) => void;
  placeholder?: string; // default "Search…"
}
export declare function ComboBox(props: ComboBoxProps): React.JSX.Element;

/** From components/forms/Dropdown.jsx. */
export interface DropdownProps {
  label?: any;
  options?: any[]; // default []
  value?: any;
  onChange?: (...args: any[]) => void;
  mixed?: boolean; // default false
  placeholder?: string; // default "Select…"
}
export declare function Dropdown(props: DropdownProps): React.JSX.Element;

/** From components/forms/FieldLabel.jsx. */
export interface FieldLabelProps {
  children?: React.ReactNode;
  value?: any;
  style?: React.CSSProperties;
}
export declare function FieldLabel(props: FieldLabelProps): React.JSX.Element;

/** From components/forms/NumberField.jsx. */
export interface NumberFieldProps {
  label?: any;
  value?: number; // default 0
  step?: number; // default 1
  min?: any;
  max?: any;
  precision?: number; // default 2
  unit?: any;
  onChange?: (...args: any[]) => void;
}
export declare function NumberField(props: NumberFieldProps): React.JSX.Element;

/** From components/forms/ProgressBar.jsx. */
export interface ProgressBarProps {
  label?: any;
  value?: any;
  indeterminate?: boolean; // default false
}
export declare function ProgressBar(props: ProgressBarProps): React.JSX.Element;

/** From components/forms/Radio.jsx. */
export interface RadioProps {
  options?: any[]; // default []
  value?: any;
  onChange?: (...args: any[]) => void;
  direction?: string; // default "column"
}
export declare function Radio(props: RadioProps): React.JSX.Element;

/** From components/forms/SearchField.jsx. */
export interface SearchFieldProps {
  value?: string; // default ""
  onChange?: (...args: any[]) => void;
  placeholder?: any;
  scopes?: any;
  scope?: any;
  onScope?: (...args: any[]) => void;
}
export declare function SearchField(props: SearchFieldProps): React.JSX.Element;

/** From components/forms/Slider.jsx. */
export interface SliderProps {
  label?: any;
  value?: number; // default 0.5
  onChange?: (...args: any[]) => void;
  mixed?: boolean; // default false
  format?: (...args: any[]) => any; // default v => v.toFixed(2)
}
export declare function Slider(props: SliderProps): React.JSX.Element;

/** From components/forms/Switch.jsx. */
export interface SwitchProps {
  on?: boolean; // default false
  onChange?: (...args: any[]) => void;
}
export declare function Switch(props: SwitchProps): React.JSX.Element;

/** From components/forms/TagInput.jsx. */
export interface TagInputProps {
  tags?: any[]; // default []
  onChange?: (...args: any[]) => void;
  placeholder?: string; // default "Add tag…"
}
export declare function TagInput(props: TagInputProps): React.JSX.Element;

/** From components/forms/TextArea.jsx. */
export interface TextAreaProps {
  label?: any;
  value?: any;
  defaultValue?: any;
  onChange?: (...args: any[]) => void;
  rows?: number; // default 3
  placeholder?: any;
}
export declare function TextArea(props: TextAreaProps): React.JSX.Element;

/** From components/forms/TextField.jsx. */
export interface TextFieldProps {
  label?: any;
  value?: any;
  defaultValue?: any;
  onChange?: (...args: any[]) => void;
  placeholder?: any;
  invalid?: boolean; // default false
  error?: any;
  mono?: boolean; // default false
  disabled?: any;
}
export declare function TextField(props: TextFieldProps): React.JSX.Element;

/** From components/forms/VectorField.jsx. */
export interface VectorFieldProps {
  label?: any;
  value?: any[]; // default [0, 0, 0]
  axes?: any;
  step?: number; // default 0.05
  precision?: number; // default 2
  onChange?: (...args: any[]) => void;
  labelWidth?: number; // default 62
}
export declare function VectorField(props: VectorFieldProps): React.JSX.Element;

/** From components/forms/wellStyle.js. */
export declare const FIELD_H: any;

/** From components/graph/GraphNode.jsx. */
export interface GraphNodeProps {
  node?: any;
  layout?: any;
  connected?: any;
  selected?: boolean; // default false
  primary?: boolean; // default false
  lifted?: boolean; // default false
  portState?: any;
  onMouseDown?: (...args: any[]) => void;
  onPortMouseDown?: (...args: any[]) => void;
  onToggleCollapse?: (...args: any[]) => void;
  onFieldChange?: (...args: any[]) => void;
  style?: React.CSSProperties;
}
export declare function GraphNode(props: GraphNodeProps): React.JSX.Element;

/** From components/graph/GraphPort.jsx. */
export interface GraphPortProps {
  type?: string; // default "float"
  connected?: boolean; // default false
  state?: string; // default "idle"
  nodeId?: any;
  portId?: any;
  side?: string; // default "in"
  title?: any;
  onMouseDown?: (...args: any[]) => void;
  style?: React.CSSProperties;
}
export declare function GraphPort(props: GraphPortProps): React.JSX.Element;

/** From components/graph/GraphWire.jsx. */
export interface GraphWireProps {
  id?: string; // default "w"
  x1?: any;
  y1?: any;
  x2?: any;
  y2?: any;
  type?: string; // default "float"
  toType?: any;
  state?: string; // default "idle"
  onMouseDown?: (...args: any[]) => void;
  onDoubleClick?: (...args: any[]) => void;
}
export declare function GraphWire(props: GraphWireProps): React.JSX.Element;

/** From components/graph/NodeCanvas.jsx. */
export interface NodeCanvasProps {
  graph?: any;
  defaultGraph?: any;
  onGraphChange?: (...args: any[]) => void;
  selection?: any;
  onSelectionChange?: (...args: any[]) => void;
  defaultView?: any;
  onViewChange?: (...args: any[]) => void;
  minimap?: boolean; // default true
  controls?: boolean; // default true
  fitOnMount?: boolean; // default true
  overlay?: any;
  library?: any;
  searchThreshold?: number; // default 12
  style?: React.CSSProperties;
}
export declare function NodeCanvas(props: NodeCanvasProps): React.JSX.Element;

/** From components/graph/NodeSearch.jsx. */
export interface NodeSearchProps {
  x?: number; // default 0
  y?: number; // default 0
  library?: any[]; // default []
  from?: any;
  threshold?: number; // default 12
  onPick?: (...args: any[]) => void;
  onClose?: (...args: any[]) => void;
  style?: React.CSSProperties;
}
export declare function NodeSearch(props: NodeSearchProps): React.JSX.Element;

/** From components/graph/graphGeometry.js. */
export declare const NODE_W: any;

/** From components/graph/graphGeometry.js. */
export declare const HEADER: any;

/** From components/graph/graphGeometry.js. */
export declare const ROW: any;

/** From components/graph/graphGeometry.js. */
export declare const PAD_T: any;

/** From components/graph/graphGeometry.js. */
export declare const PAD_B: any;

/** From components/graph/graphGeometry.js. */
export declare const FIELD_ROW: any;

/** From components/graph/graphGeometry.js. */
export declare const PORT_TYPES: any;

/** From components/graph/graphGeometry.js. */
export declare const REROUTE: any;

/** From components/hud/HoverRef.jsx. */
export interface HoverRefProps {
  children?: React.ReactNode;
  card?: any;
  content?: any;
  colour?: any;
  delay?: number; // default 220
  width?: number; // default 240
  side?: string; // default "bottom"
  underline?: string; // default "dotted"
  onClick?: (...args: any[]) => void;
}
export declare function HoverRef(props: HoverRefProps): React.JSX.Element;

/** From components/hud/ItemSlot.jsx. */
export interface ItemSlotProps {
  item?: any;
  slot?: any;
  slotIcon?: any;
  size?: number; // default 40
  selected?: boolean; // default false
  disabled?: boolean; // default false
  onClick?: (...args: any[]) => void;
  title?: any;
}
export declare function ItemSlot(props: ItemSlotProps): React.JSX.Element;

/** From components/hud/StatBar.jsx. */
export interface StatBarProps {
  label?: any;
  value?: number; // default 0
  max?: number; // default 1
  low?: any;
  critical?: any;
  format?: any;
  labelWidth?: number; // default 72
  showValue?: boolean; // default true
  tone?: any;
  height?: number; // default 6
  title?: any;
  onMouseEnter?: (...args: any[]) => void;
  onMouseLeave?: (...args: any[]) => void;
}
export declare function StatBar(props: StatBarProps): React.JSX.Element;

/** From components/hud/WorldMarker.jsx. */
export interface WorldMarkerProps {
  x?: any;
  y?: any;
  bounds?: any;
  margin?: number; // default 16
  icon?: string; // default "warning"
  tone?: string; // default "warn"
  label?: any;
  detail?: any;
  onClick?: (...args: any[]) => void;
  size?: number; // default 20
}
export declare function WorldMarker(props: WorldMarkerProps): React.JSX.Element;

/** From components/inspector/FileField.jsx. */
export interface FileFieldProps {
  label?: string; // default "File"
  file?: any;
  mixed?: boolean; // default false
  mixedCount?: any;
  accept?: string; // default "png · ktx2 · exr"
  onBrowse?: (...args: any[]) => void;
  onClear?: (...args: any[]) => void;
  labelWidth?: number; // default 52
}
export declare function FileField(props: FileFieldProps): React.JSX.Element;

/** From components/inspector/Inspector.jsx. */
export interface InspectorProps {
  tab?: string; // default "Inspector"
  selection?: string; // default "single"
  name?: any;
  path?: any;
  count?: number; // default 3
  dirty?: boolean; // default false
  onApply?: (...args: any[]) => void;
  onRevert?: (...args: any[]) => void;
  onDelete?: (...args: any[]) => void;
  onClose?: (...args: any[]) => void;
  children?: React.ReactNode;
  maxBodyHeight?: number; // default 452
}
export declare function Inspector(props: InspectorProps): React.JSX.Element;

/** From components/inspector/PropertyGroup.jsx. */
export interface PropertyGroupProps {
  title?: any;
  summary?: any;
  defaultOpen?: boolean; // default true
  children?: React.ReactNode;
}
export declare function PropertyGroup(props: PropertyGroupProps): React.JSX.Element;

/** From components/inspector/PropertyRow.jsx. */
export interface PropertyRowProps {
  label?: any;
  value?: any;
  step?: number; // default 0.1
  precision?: number; // default 2
  unit?: any;
  mixed?: boolean; // default false
  onChange?: (...args: any[]) => void;
  labelWidth?: number; // default 52
  children?: React.ReactNode;
}
export declare function PropertyRow(props: PropertyRowProps): React.JSX.Element;

/** From components/keys/Button.jsx. */
export interface ButtonProps {
  variant?: string; // default "default"
  icon?: any;
  children?: React.ReactNode;
  disabled?: any;
  flex?: any;
  onClick?: (...args: any[]) => void;
  style?: React.CSSProperties;
}
export declare function Button(props: ButtonProps): React.JSX.Element;

/** From components/keys/SplitButton.jsx. Split key: the main half runs the action, the ▾ half opens a MenuSheet of alternatives. */
export interface SplitButtonProps {
  variant?: string; // default "default"; "primary" | "default" | "danger"
  children?: React.ReactNode;
  onClick?: (...args: any[]) => void;
  items?: any[]; // default []; MenuSheet items, current one radio: true
  onSelect?: (label: string) => void;
  disabled?: boolean; // default false
  menuDisabled?: boolean;
  menuTitle?: any;
  menuMinWidth?: number; // default 200
  align?: string; // default "end"; "start" | "end"
  title?: any;
  style?: React.CSSProperties;
}
export declare function SplitButton(props: SplitButtonProps): React.JSX.Element;

/** From components/keys/FilterChip.jsx. */
export interface FilterChipProps {
  on?: boolean; // default false
  onChange?: (...args: any[]) => void;
  children?: React.ReactNode;
}
export declare function FilterChip(props: FilterChipProps): React.JSX.Element;

/** From components/keys/Icon.jsx. */
export interface IconProps {
  name?: any;
  weight?: string; // default "regular"
  size?: any;
  style?: React.CSSProperties;
  title?: any;
}
export declare function Icon(props: IconProps): React.JSX.Element;

/** From components/keys/IconKey.jsx. */
export interface IconKeyProps {
  glyph?: any;
  size?: number; // default 24
  tone?: string; // default "default"
  held?: any;
  hollow?: any;
  disabled?: any;
  travel?: any;
  title?: any;
  onClick?: (...args: any[]) => void;
}
export declare function IconKey(props: IconKeyProps): React.JSX.Element;

/** From components/keys/Key.jsx. */
export interface KeyProps {
  tone?: string; // default "default"
  held?: boolean; // default false
  disabled?: boolean; // default false
  hollow?: boolean; // default false
  travel?: any;
  radius?: any;
  size?: any;
  width?: any;
  pad?: any;
  fontSize?: number; // default 11
  mono?: boolean; // default false
  block?: boolean; // default false
  flex?: boolean; // default false
  color?: any;
  title?: any;
  onClick?: (...args: any[]) => void;
  children?: React.ReactNode;
  style?: React.CSSProperties;
  faceStyle?: React.CSSProperties;
  focusable?: any;
  ring?: boolean; // default false
}
export declare function Key(props: KeyProps): React.JSX.Element;

/** From components/keys/Keycap.jsx. */
export interface KeycapProps {
  keys?: any[]; // default []
  variant?: string; // default "cap"
  context?: string; // default "idle"
}
export declare function Keycap(props: KeycapProps): React.JSX.Element;

/** From components/keys/Toolbar.jsx. */
export interface ToolbarProps {
  tools?: any[]; // default []
  value?: any;
  onChange?: (...args: any[]) => void;
  vertical?: boolean; // default false
  tone?: string; // default "default"
}
export declare function Toolbar(props: ToolbarProps): React.JSX.Element;

/** From components/layout/Breadcrumb.jsx. */
export interface BreadcrumbProps {
  items?: any[]; // default []
  onSelect?: (...args: any[]) => void;
}
export declare function Breadcrumb(props: BreadcrumbProps): React.JSX.Element;

/** From components/layout/DocumentTabs.jsx. */
export interface DocumentTabsProps {
  docs?: any[]; // default []
  value?: any;
  onChange?: (...args: any[]) => void;
  onClose?: (...args: any[]) => void;
  children?: React.ReactNode;
  gap?: any;
  inset?: any;
  tabPadding?: any;
}
export declare function DocumentTabs(props: DocumentTabsProps): React.JSX.Element;

/** From components/layout/Group.jsx. */
export interface GroupProps {
  title?: any;
  summary?: any;
  defaultOpen?: boolean; // default true
  children?: React.ReactNode;
}
export declare function Group(props: GroupProps): React.JSX.Element;

/** From components/layout/Modal.jsx. */
export interface ModalProps {
  title?: any;
  children?: React.ReactNode;
  actions?: any;
  width?: number; // default 300
  inline?: boolean; // default false
  onClose?: (...args: any[]) => void;
  tone?: any;
  icon?: any;
  role?: string; // default "dialog"
  autoFocus?: boolean; // default true
  dismissOnBackdrop?: boolean; // default false
}
export declare function Modal(props: ModalProps): React.JSX.Element;

/** From components/layout/Pager.jsx. */
export interface PagerProps {
  page?: number; // default 1
  count?: number; // default 1
  onChange?: (...args: any[]) => void;
}
export declare function Pager(props: PagerProps): React.JSX.Element;

/** From components/layout/Panel.jsx. */
export interface PanelProps {
  title?: any;
  aside?: any;
  children?: React.ReactNode;
  gap?: number; // default 11
  padding?: number; // default 14
  style?: React.CSSProperties;
}
export declare function Panel(props: PanelProps): React.JSX.Element;

/** From components/layout/Popover.jsx. */
export interface PopoverProps {
  title?: any;
  onClose?: (...args: any[]) => void;
  width?: number; // default 212
  children?: React.ReactNode;
  style?: React.CSSProperties;
}
export declare function Popover(props: PopoverProps): React.JSX.Element;

/** From components/layout/ScrollArea.jsx. */
export interface ScrollAreaProps {
  height?: number; // default 176
  children?: React.ReactNode;
  overlay?: boolean; // default false
  fade?: boolean; // default false
  style?: React.CSSProperties;
}
export declare function ScrollArea(props: ScrollAreaProps): React.JSX.Element;

/** From components/layout/SegmentedTabs.jsx. */
export interface SegmentedTabsProps {
  tabs?: any[]; // default []
  value?: any;
  onChange?: (...args: any[]) => void;
  tabPadding?: any;
}
export declare function SegmentedTabs(props: SegmentedTabsProps): React.JSX.Element;

/** From components/layout/Separator.jsx. */
export interface SeparatorProps {
  variant?: string; // default "rule"
  label?: any;
}
export declare function Separator(props: SeparatorProps): React.JSX.Element;

/** From components/layout/Sheet.jsx. */
export interface SheetProps {
  title?: any;
  description?: any;
  children?: React.ReactNode;
  actions?: any;
  meta?: any;
  width?: number; // default 340
  tone?: any;
  icon?: any;
  center?: boolean; // default false
  align?: string; // default "center"
  onSubmit?: (...args: any[]) => void;
  surfaceRef?: any;
  role?: any;
  labelId?: any;
  onKeyDown?: (...args: any[]) => void;
  onMouseDown?: (...args: any[]) => void;
  surfaceProps?: any;
}
export declare function Sheet(props: SheetProps): React.JSX.Element;

/** From components/layout/SpanTabs.jsx. */
export interface SpanTabsProps {
  tabs?: any[]; // default []
  value?: any;
  onChange?: (...args: any[]) => void;
  height?: number; // default 27
  gap?: any;
  inset?: any;
  tabPadding?: any;
  style?: React.CSSProperties;
}
export declare function SpanTabs(props: SpanTabsProps): React.JSX.Element;

/** From components/layout/Splitter.jsx. */
export interface SplitterProps {
  orientation?: string; // default "vertical"
  onDrag?: (...args: any[]) => void;
}
export declare function Splitter(props: SplitterProps): React.JSX.Element;

/** From components/media/AudioPlayer.jsx. */
export declare const VolGlyph: any;

/** From components/media/AudioPlayer.jsx. */
export interface AudioPlayerProps {
  src?: any;
  duration?: number; // default 0
  title?: any;
  meta?: any;
  compact?: boolean; // default false
  loop?: boolean; // default false
  volume?: boolean; // default true
}
export declare function AudioPlayer(props: AudioPlayerProps): React.JSX.Element;

/** From components/media/PlayButton.jsx. */
export interface PlayButtonProps {
  state?: string; // default "paused"
  onClick?: (...args: any[]) => void;
  size?: number; // default 24
  progress?: any;
  title?: any;
  disabled?: any;
}
export declare function PlayButton(props: PlayButtonProps): React.JSX.Element;

/** From components/media/Scrubber.jsx. */
export interface ScrubberProps {
  value?: number; // default 0
  max?: number; // default 1
  buffered?: any;
  onSeek?: (...args: any[]) => void;
  onScrub?: (...args: any[]) => void;
  step?: any;
  format?: any; // default __ds_scope.fmtTime
  knob?: boolean; // default true
  label?: string; // default "Seek"
  disabled?: boolean; // default false
  tip?: boolean; // default true
}
export declare function Scrubber(props: ScrubberProps): React.JSX.Element;

/** From components/media/VideoPlayer.jsx. */
export interface VideoPlayerProps {
  src?: any;
  poster?: any;
  duration?: number; // default 0
  aspect?: string; // default "16 / 9"
  loop?: boolean; // default false
  title?: any;
}
export declare function VideoPlayer(props: VideoPlayerProps): React.JSX.Element;

/** From components/mobile/AppBar.jsx. */
export interface AppBarProps {
  title?: any;
  subtitle?: any;
  status?: any;
  leading?: any[]; // default []
  trailing?: any[]; // default []
  safeTop?: number; // default 0
}
export declare function AppBar(props: AppBarProps): React.JSX.Element;

/** From components/mobile/ChipRail.jsx. */
export interface ChipRailProps {
  items?: any[]; // default []
  value?: any;
  onChange?: (...args: any[]) => void;
  multi?: boolean; // default true
  all?: string; // default "All"
  inset?: number; // default 16
}
export declare function ChipRail(props: ChipRailProps): React.JSX.Element;

/** From components/mobile/Composer.jsx. */
export interface ComposerProps {
  value?: string; // default ""
  onChange?: (...args: any[]) => void;
  onSend?: (...args: any[]) => void;
  onStop?: (...args: any[]) => void;
  running?: boolean; // default false
  offline?: boolean; // default false
  context?: any;
  onContext?: (...args: any[]) => void;
  placeholder?: string; // default "Send a message…"
  safeBottom?: number; // default 0
  disabled?: boolean; // default false
}
export declare function Composer(props: ComposerProps): React.JSX.Element;

/** From components/mobile/FormField.jsx. */
export interface FormFieldProps {
  label?: any;
  help?: any;
  error?: any;
  inline?: boolean; // default false
  readout?: any;
  children?: React.ReactNode;
}
export declare function FormField(props: FormFieldProps): React.JSX.Element;

/** From components/mobile/ListRow.jsx. */
export interface ListRowProps {
  title?: any;
  subtitle?: any;
  leading?: any;
  status?: any;
  badge?: any;
  meta?: any;
  metaTone?: any;
  trailing?: any;
  selected?: any;
  disabled?: any;
  onClick?: (...args: any[]) => void;
  height?: any;
}
export declare function ListRow(props: ListRowProps): React.JSX.Element;

/** From components/mobile/ListSection.jsx. */
export interface ListSectionProps {
  title?: any;
  caption?: any;
  leading?: any;
  count?: any;
  action?: any;
  variant?: string; // default "bar"
  sticky?: boolean; // default true
  fold?: any;
  children?: React.ReactNode;
}
export declare function ListSection(props: ListSectionProps): React.JSX.Element;

/** From components/mobile/QuotaRow.jsx. */
export interface QuotaRowProps {
  label?: any;
  used?: number; // default 0
  pace?: any;
  caption?: any;
  format?: (...args: any[]) => any; // default v => Math.round(v * 100) + "%"
}
export declare function QuotaRow(props: QuotaRowProps): React.JSX.Element;

/** From components/mobile/SaveBar.jsx. */
export interface SaveBarProps {
  dirty?: boolean; // default false
  message?: string; // default "Unsaved changes"
  onRevert?: (...args: any[]) => void;
  onSave?: (...args: any[]) => void;
  saving?: boolean; // default false
  safeBottom?: number; // default 0
}
export declare function SaveBar(props: SaveBarProps): React.JSX.Element;

/** From components/mobile/SplitView.jsx. */
export interface SplitViewProps {
  master?: any;
  detail?: any;
  showDetail?: boolean; // default false
  masterWidth?: number; // default 300
  breakpoint?: number; // default 700
  empty?: any;
}
export declare function SplitView(props: SplitViewProps): React.JSX.Element;

/** From components/mobile/TabBar.jsx. */
export interface TabBarProps {
  tabs?: any[]; // default []
  value?: any;
  onChange?: (...args: any[]) => void;
  safeBottom?: number; // default 0
  orientation?: string; // default "bar"
  safeTop?: number; // default 0
  width?: number; // default 76
}
export declare function TabBar(props: TabBarProps): React.JSX.Element;

/** From components/mobile/TouchSheet.jsx. */
export interface TouchSheetProps {
  open?: boolean; // default true
  onClose?: (...args: any[]) => void;
  onBack?: (...args: any[]) => void;
  title?: any;
  subtitle?: any;
  trailing?: any[]; // default []
  layout?: string; // default "auto"
  width?: number; // default 560
  contained?: boolean; // default false
  safeTop?: number; // default 0
  safeBottom?: number; // default 0
  children?: React.ReactNode;
}
export declare function TouchSheet(props: TouchSheetProps): React.JSX.Element;

/** From components/palette/CommandPalette.jsx. */
export interface CommandPaletteProps {
  open?: boolean; // default true
  commands?: any[]; // default []
  recent?: any[]; // default []
  onRun?: (...args: any[]) => void;
  onClose?: (...args: any[]) => void;
  placeholder?: string; // default "Type a command…"
  width?: number; // default 460
  inline?: boolean; // default false
}
export declare function CommandPalette(props: CommandPaletteProps): React.JSX.Element;

/** From components/palette/HotkeySheet.jsx. */
export interface HotkeySheetProps {
  open?: boolean; // default true
  groups?: any[]; // default []
  onClose?: (...args: any[]) => void;
  onEdit?: (...args: any[]) => void;
  title?: string; // default "Keyboard Shortcuts"
  width?: number; // default 720
  inline?: boolean; // default false
}
export declare function HotkeySheet(props: HotkeySheetProps): React.JSX.Element;

/** From components/profiler/FrameGraph.jsx. */
export interface FrameGraphProps {
  frames?: any[]; // default []
  budget?: number; // default 1000 / 60
  max?: any;
  range?: any;
  onRangeChange?: (...args: any[]) => void;
  hovered?: any;
  onHover?: (...args: any[]) => void;
  firstId?: number; // default 0
  height?: number; // default 56
  summary?: boolean; // default true
}
export declare function FrameGraph(props: FrameGraphProps): React.JSX.Element;

/** From components/profiler/ZoneTimeline.jsx. */
export interface ZoneTimelineProps {
  threads?: any[]; // default []
  frames?: any[]; // default []
  view?: any;
  defaultView?: any;
  onViewChange?: (...args: any[]) => void;
  selected?: any;
  onSelect?: (...args: any[]) => void;
  laneHeight?: number; // default 18
  budget?: number; // default 1000 / 60
  firstId?: number; // default 0
  minSpan?: number; // default 1e-4
}
export declare function ZoneTimeline(props: ZoneTimelineProps): React.JSX.Element;

/** From components/settings/SettingRow.jsx. */
export declare const SettingsHost: any;

/** From components/settings/SettingRow.jsx. */
export interface SettingRowProps {
  setting?: any;
  value?: any;
  onChange?: (...args: any[]) => void;
  highlight?: any;
  controlWidth?: number; // default 200
  fs?: any;
  rootLabel?: string; // default "~"
  places?: any;
}
export declare function SettingRow(props: SettingRowProps): React.JSX.Element;

/** From components/settings/SettingList.jsx. */
export interface SettingSectionProps {
  title?: any;
  count?: any;
  action?: any;
  description?: any;
  children?: React.ReactNode;
}
export declare function SettingSection(props: SettingSectionProps): React.JSX.Element;

/** From components/settings/SettingList.jsx. */
export interface SettingStatusProps {
  tone?: string; // default "idle"
  label?: any;
  detail?: any;
}
export declare function SettingStatus(props: SettingStatusProps): React.JSX.Element;

/** From components/settings/SettingList.jsx. */
export interface SettingFieldProps {
  label?: any;
  hint?: any;
  error?: any;
  children?: React.ReactNode;
}
export declare function SettingField(props: SettingFieldProps): React.JSX.Element;

/** From components/settings/SettingList.jsx. */
export interface SettingListProps {
  items?: any[]; // default []
  renderRow?: (...args: any[]) => any;
  renderEditor?: (...args: any[]) => any;
  editing?: any; // default null
  onEdit?: (...args: any[]) => void;
  onDone?: (...args: any[]) => void;
  onRemove?: (...args: any[]) => void;
  onToggle?: (...args: any[]) => void;
  onReorder?: (...args: any[]) => void;
  numbered?: boolean; // default true
  reorderable?: boolean; // default true
  editTitle?: (...args: any[]) => any;
  editFooter?: (...args: any[]) => any;
  removeLabel?: (...args: any[]) => any;
  empty?: any;
}
export declare function SettingList(props: SettingListProps): React.JSX.Element;

/** From components/settings/SettingsPanel.jsx. */
export interface SettingsPanelProps {
  schema?: any[]; // default []
  values?: Record<string, any>; // default {}
  onChange?: (...args: any[]) => void;
  tab?: any;
  onTab?: (...args: any[]) => void;
  page?: any;
  onPage?: (...args: any[]) => void;
  query?: any;
  onQuery?: (...args: any[]) => void;
  onClose?: (...args: any[]) => void;
  file?: any;
  frameless?: boolean; // default false
  width?: number; // default 640
  height?: number; // default 460
  navWidth?: number; // default 158
  fs?: any;
  rootLabel?: string; // default "~"
  places?: any;
  favourites?: any;
  onFavouritesChange?: (...args: any[]) => void;
}
export declare function SettingsPanel(props: SettingsPanelProps): React.JSX.Element;

/** From components/sidebar/DockSection.jsx. */
export interface DockSectionProps {
  title?: any;
  count?: any;
  actions?: any;
  toolbar?: any;
  children?: React.ReactNode;
  collapsed?: boolean; // default false
  onToggle?: (...args: any[]) => void;
  first?: boolean; // default false
  scroll?: boolean; // default false
  pad?: boolean; // default false
}
export declare function DockSection(props: DockSectionProps): React.JSX.Element;

/** From components/sidebar/DockStack.jsx. */
export interface DockStackProps {
  children?: React.ReactNode;
  style?: React.CSSProperties;
}
export declare function DockStack(props: DockStackProps): React.JSX.Element;

/** From components/timeline/Timeline.jsx. */
export interface TimelineProps {
  tracks?: any[]; // default []
  onChange?: (...args: any[]) => void;
  length?: number; // default 240
  fps?: number; // default 24
  frame?: any;
  onFrame?: (...args: any[]) => void;
  playing?: any;
  onPlay?: (...args: any[]) => void;
  range?: any;
  onRange?: (...args: any[]) => void;
  loop?: boolean; // default true
  markers?: any[]; // default []
  onMarkers?: (...args: any[]) => void;
  height?: any;
  headerWidth?: number; // default 176
  zoom?: number; // default 6
}
export declare function Timeline(props: TimelineProps): React.JSX.Element;

/** From components/viewport/HudBar.jsx. */
export declare const HudGlassStyle: any;

/** From components/viewport/HudBar.jsx. */
export interface HudBarProps {
  children?: React.ReactNode;
  vertical?: boolean; // default false
  style?: React.CSSProperties;
}
export declare function HudBar(props: HudBarProps): React.JSX.Element;

/** From components/viewport/HudBar.jsx. */
export interface HudSepProps {
  vertical?: boolean; // default false
}
export declare function HudSep(props: HudSepProps): React.JSX.Element;

/** From components/viewport/HudBar.jsx. */
export interface HudKeyProps {
  on?: any;
  onClick?: (...args: any[]) => void;
  title?: any;
  children?: React.ReactNode;
  width?: any;
  mono?: any;
  disabled?: any;
}
export declare function HudKey(props: HudKeyProps): React.JSX.Element;

/** From components/viewport/HudBar.jsx. */
export interface HudSelectProps {
  value?: any;
  options?: any[]; // default []
  onChange?: (...args: any[]) => void;
  title?: any;
  caption?: any;
  up?: boolean; // default false
}
export declare function HudSelect(props: HudSelectProps): React.JSX.Element;

/** From components/viewport/TransformGizmo.jsx. */
export interface TransformGizmoProps {
  mode?: string; // default "move"
  x?: number; // default 0
  y?: number; // default 0
  yaw?: number; // default 35
  pitch?: number; // default 25
  basis?: any; // default ID
  size?: number; // default 92
  unitsPerPx?: number; // default 0.02
  snap?: Record<string, any>; // default {}
  active?: any;
  onTransform?: (...args: any[]) => void;
  onHover?: (...args: any[]) => void;
}
export declare function TransformGizmo(props: TransformGizmoProps): React.JSX.Element;

/** From components/viewport/TransformReadout.jsx. */
export interface TransformReadoutProps {
  mode?: string; // default "move"
  axis?: any;
  values?: any[]; // default [0, 0, 0]
  unit?: any;
  precision?: number; // default 2
  snap?: any;
  typed?: any;
  x?: number; // default 0
  y?: number; // default 0
  hints?: boolean; // default true
}
export declare function TransformReadout(props: TransformReadoutProps): React.JSX.Element;

/** From components/viewport/TransformReadout.jsx. */
export interface SelectionMarqueeProps {
  x0?: any;
  y0?: any;
  x1?: any;
  y1?: any;
  mode?: string; // default "replace"
  count?: any;
}
export declare function SelectionMarquee(props: SelectionMarqueeProps): React.JSX.Element;

/** From components/viewport/TransformReadout.jsx. */
export interface MeasureLineProps {
  a?: any;
  b?: any;
  label?: any;
  snapped?: any[]; // default [false, false]
}
export declare function MeasureLine(props: MeasureLineProps): React.JSX.Element;

/** From components/viewport/TransformReadout.jsx. */
export interface ViewportStatsProps {
  rows?: any[]; // default []
  title?: any;
}
export declare function ViewportStats(props: ViewportStatsProps): React.JSX.Element;

/** From components/viewport/ViewGizmo.jsx. */
export interface ViewGizmoProps {
  yaw?: number; // default 35
  pitch?: number; // default 25
  ortho?: boolean; // default false
  view?: any;
  onSnap?: (...args: any[]) => void;
  onOrbit?: (...args: any[]) => void;
  onToggleOrtho?: (...args: any[]) => void;
  size?: number; // default 84
}
export declare function ViewGizmo(props: ViewGizmoProps): React.JSX.Element;

/** From components/windows/FloatingWindow.jsx. */
export interface FloatingWindowProps {
  title?: any;
  children?: React.ReactNode;
  footer?: any;
  meta?: any;
  x?: number; // default 24
  y?: number; // default 24
  width?: number; // default 264
  height?: any;
  minWidth?: number; // default 200
  minHeight?: number; // default 120
  active?: boolean; // default true
  collapsed?: any;
  defaultCollapsed?: boolean; // default false
  kind?: string; // default "operation"
  live?: boolean; // default false
  docking?: boolean; // default false
  refusing?: boolean; // default false
  flush?: boolean; // default false
  dockGlyph?: string; // default "⇲"
  onDock?: (...args: any[]) => void;
  onDragEnd?: (...args: any[]) => void;
  onCollapse?: (...args: any[]) => void;
  onClose?: (...args: any[]) => void;
  onFocus?: (...args: any[]) => void;
  onMove?: (...args: any[]) => void;
  onResize?: (...args: any[]) => void;
  resizable?: boolean; // default true
  style?: React.CSSProperties;
}
export declare function FloatingWindow(props: FloatingWindowProps): React.JSX.Element;
