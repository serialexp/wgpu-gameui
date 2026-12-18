// Shows one of Forge's authored component cards (components/<group>/<name>.card.html) inside a
// Design System preview frame. The card file stays the single source; this script only hosts it.
// The frame already loads tokens.css, bundle.css, React and bundle.js, so the card's own copies of
// styles.css, React and _ds_bundle.js are skipped; everything else the card loads runs as written.
(function () {
  var me = document.currentScript;
  var cardUrl = new URL(me.getAttribute("data-card"), me.src).href;
  var host = document.getElementById(me.getAttribute("data-root") || "forge-card") || document.body;

  function addScript(src, code) {
    return new Promise(function (done) {
      var s = document.createElement("script");
      if (src) { s.src = src; s.onload = done; s.onerror = done; }
      else { s.textContent = code; }
      document.body.appendChild(s);
      if (!src) done();
    });
  }
  function skip(src) {
    if (/\/styles\.css$/.test(src)) return true;
    if (/_ds_bundle\.js$/.test(src) && window.ForgeDesignSystem_1f8b3b && window.ForgeDesignSystem_1f8b3b.Key) return true;
    if (/react(-dom)?@[\d.]+\/umd\//.test(src) && window.React && window.ReactDOM) return true;
    return false;
  }

  // The frame's own copy of bundle.css can arrive inlined, where its relative @imports of tokens/*.css
  // resolve nowhere. Check what actually resolved and link anything missing by its real URL. tokens.css is
  // linked only when the frame gave none, so a value edited on the page still wins.
  var componentsUrl = new URL("./", me.src).href;
  function addSheet(href) { var l = document.createElement("link"); l.rel = "stylesheet"; l.href = href; document.head.appendChild(l); }
  var rootStyle = getComputedStyle(document.documentElement);
  if (!rootStyle.getPropertyValue("--accent").trim()) addSheet(new URL("../tokens.css", componentsUrl).href);
  if (!rootStyle.getPropertyValue("--key-face").trim()) addSheet(new URL("bundle.css", componentsUrl).href);

  fetch(cardUrl).then(function (r) { return r.text(); }).then(async function (html) {
    var doc = new DOMParser().parseFromString(html, "text/html");
    var bodyStyle = doc.body.getAttribute("style");
    if (bodyStyle) document.body.setAttribute("style", (document.body.getAttribute("style") || "") + ";" + bodyStyle);

    var headNodes = Array.prototype.slice.call(doc.head.children);
    for (var i = 0; i < headNodes.length; i++) {
      var n = headNodes[i], tag = n.tagName;
      if (tag === "LINK" && /stylesheet/i.test(n.getAttribute("rel") || "")) {
        var href = new URL(n.getAttribute("href"), cardUrl).href;
        if (skip(href)) continue;
        var l = document.createElement("link"); l.rel = "stylesheet"; l.href = href; document.head.appendChild(l);
      } else if (tag === "STYLE") {
        document.head.appendChild(document.importNode(n, true));
      } else if (tag === "SCRIPT") {
        var src = n.getAttribute("src");
        if (src) { var abs = new URL(src, cardUrl).href; if (!skip(abs)) await addScript(abs); }
        else await addScript(null, n.textContent);
      }
    }

    var bodyNodes = Array.prototype.slice.call(doc.body.childNodes);
    for (var j = 0; j < bodyNodes.length; j++) {
      var b = bodyNodes[j];
      if (b.nodeName === "SCRIPT") {
        var bsrc = b.getAttribute("src");
        if (bsrc) { var babs = new URL(bsrc, cardUrl).href; if (!skip(babs)) await addScript(babs); continue; }
        var code = b.textContent, type = b.getAttribute("type") || "";
        if (/babel/.test(type)) {
          var presets = (b.getAttribute("data-presets") || "react").split(",").map(function (p) { return p.trim(); });
          code = window.Babel.transform(code, { presets: presets }).code;
        }
        await addScript(null, code);
      } else {
        host.appendChild(document.importNode(b, true));
      }
    }
  }).catch(function (e) {
    host.textContent = "Card failed to load: " + e;
  });
})();
