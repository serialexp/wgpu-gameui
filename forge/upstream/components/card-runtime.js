// Card runtime: use the compiled bundle namespace if present; otherwise transpile the
// component sources in-browser so cards render before the bundle exists.
(function () {
  var root = new URL("./", document.currentScript.src).href;
  var FILES = ["keys/Button.jsx","keys/FilterChip.jsx","keys/IconKey.jsx","keys/Key.jsx","keys/Keycap.jsx","keys/Toolbar.jsx","forms/Checkbox.jsx","editors/ColorPicker.jsx","forms/ComboBox.jsx","editors/CurveEditor.jsx","forms/Dropdown.jsx","forms/FieldLabel.jsx","editors/GradientRamp.jsx","forms/NumberField.jsx","forms/ProgressBar.jsx","forms/Radio.jsx","forms/SearchField.jsx","forms/Slider.jsx","forms/Switch.jsx","forms/TagInput.jsx","forms/TextArea.jsx","forms/TextField.jsx","forms/VectorField.jsx","layout/Breadcrumb.jsx","layout/DocumentTabs.jsx","layout/Group.jsx","layout/Modal.jsx","layout/Pager.jsx","layout/Panel.jsx","layout/Popover.jsx","layout/ScrollArea.jsx","layout/SegmentedTabs.jsx","layout/SpanTabs.jsx","layout/Separator.jsx","layout/Splitter.jsx","data/AssetGrid.jsx","data/Waffle.jsx","data/CountBubble.jsx","data/DragList.jsx","data/DropZone.jsx","data/Table.jsx","data/Tree.jsx","data/Thumb.jsx","feedback/Placeholder.jsx","feedback/StatusIcon.jsx","feedback/StatusDot.jsx","mobile/AppBar.jsx","mobile/TabBar.jsx","mobile/ListRow.jsx","mobile/ListSection.jsx","mobile/TouchSheet.jsx","mobile/Composer.jsx","mobile/SplitView.jsx","mobile/FormField.jsx","mobile/SaveBar.jsx","mobile/ChipRail.jsx","mobile/QuotaRow.jsx","feedback/Badge.jsx","feedback/Banner.jsx","feedback/BusyDots.jsx","feedback/EmptyState.jsx","feedback/Skeleton.jsx","feedback/Spinner.jsx","feedback/Toast.jsx","feedback/Tooltip.jsx","dialogs/AlertDialog.jsx","dialogs/ConfirmDialog.jsx","dialogs/PromptDialog.jsx","chrome/ContextMenu.jsx","chrome/DockPanel.jsx","chrome/MenuBar.jsx","chrome/MenuSheet.jsx","chrome/StatusBar.jsx","windows/FloatingWindow.jsx","sidebar/DockSection.jsx","sidebar/DockStack.jsx","data/ListView.jsx","inspector/FileField.jsx","inspector/Inspector.jsx","inspector/PropertyGroup.jsx","inspector/PropertyRow.jsx","palette/CommandPalette.jsx","chrome/Console.jsx","settings/SettingRow.jsx","settings/SettingList.jsx","settings/SettingsPanel.jsx","data/BarChart.jsx","data/ScatterPlot.jsx","data/MiniMeter.jsx","graph/GraphPort.jsx","graph/GraphWire.jsx","graph/GraphNode.jsx","graph/NodeSearch.jsx","graph/NodeCanvas.jsx","chrome/StatusDetail.jsx","chrome/ToolRail.jsx","code/CodeView.jsx","code/CodeEditor.jsx","profiler/FrameGraph.jsx","profiler/ZoneTimeline.jsx","hud/StatBar.jsx","hud/ItemSlot.jsx","hud/WorldMarker.jsx","hud/HoverRef.jsx"];
  window.loadForge = async function () {
    var ns = window.ForgeDS || Object.keys(window).map(function (k) { try { var v = window[k]; return v && typeof v === "object" && v !== window && v.Key && v.Inspector && v.Badge ? v : null; } catch (e) { return null; } }).find(Boolean);
    // Use the bundle as-is when it has every component; otherwise transpile only the missing files
    // (plus their deps) and merge. Keeps cards instant; new components render before the bundle rebuilds.
    if (ns) {
      var missing = FILES.filter(function (p) { return !ns[p.split("/").pop().replace(/\.jsx$/, "")]; });
      if (!missing.length) return ns;
      try { return Object.assign({}, ns, await fromSource(missing)); } catch (e) { console.warn("card-runtime: source load failed, using bundle", e); return ns; }
    }
    return fromSource(FILES);
  };
  async function fromSource(LIST) {
    var cache = {}, src = {};
    async function fetchAll(list) {
      await Promise.all(list.map(async function (p) { if (src[p] == null) { src[p] = await (await fetch(root + p)).text(); } }));
    }
    function norm(from, rel) { var parts = from.split("/"); parts.pop(); rel.split("/").forEach(function (s) { if (s === "..") parts.pop(); else if (s !== ".") parts.push(s); }); return parts.join("/"); }
    var deps = new Set(LIST);
    await fetchAll(LIST);
    var found = true;
    while (found) { found = false; Object.keys(src).forEach(function (p) { (src[p].match(/from\s+"(\.[^"]+)"/g) || []).forEach(function (m) { var d = norm(p, m.match(/"(.+)"/)[1]); if (!deps.has(d)) { deps.add(d); found = true; } }); }); if (found) await fetchAll(Array.from(deps)); }
    function req(p) {
      if (cache[p]) return cache[p].exports;
      var mod = { exports: {} }; cache[p] = mod;
      var code = Babel.transform(src[p], { presets: [["env", { modules: "commonjs" }], "react"], filename: p }).code;
      new Function("require", "module", "exports", code)(function (r) { return r === "react" ? window.React : req(norm(p, r)); }, mod, mod.exports);
      return mod.exports;
    }
    var out = {};
    LIST.forEach(function (p) { Object.assign(out, req(p)); });
    return out;
  }
  window.mountForge = function (render) {
    window.loadForge().then(function (DS) { ReactDOM.createRoot(document.getElementById("root")).render(React.createElement(render(DS))); })
      .catch(function (e) { document.getElementById("root").textContent = String(e); console.error(e); });
  };
})();
