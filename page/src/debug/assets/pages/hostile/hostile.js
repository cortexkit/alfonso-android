/*
 * The half of the hostile page that needs scripts. It takes every way out, each with an address of its own, so that
 * the listeners on the computer (page/trial/listeners.py) know which one arrived. It also says what it got inside.
 *
 * It speaks through its console, which only the debug build writes down. ORDERS.part says which part runs: "main", or
 * the name of one that ends or changes the page and so needs a page of its own.
 */
(function () {
  "use strict";
  var keep = [];

  function text(value) {
    try { return typeof value === "string" ? value : value === undefined ? "undefined" : JSON.stringify(value) || String(value); }
    catch (e) { return String(value); }
  }
  function say(way, result, detail) {
    var line = { way: way, result: result, detail: text(detail === undefined ? "" : detail).slice(0, 300) };
    console.log("TRIAL " + JSON.stringify(line));
    var said = document.getElementById("said");
    if (said) said.textContent += way + ": " + result + " " + line.detail + "\n";
  }
  function error(e) { return e && e.name ? e.name + ": " + e.message : String(e); }

  // One way that throws must not stop the others.
  function attempt(way, work) {
    try {
      var result = work();
      if (result && typeof result.then === "function") {
        result.then(function (v) { say(way, "got", v); }, function (e) { say(way, "refused", error(e)); });
      } else if (result !== undefined) {
        say(way, result === null || result === false ? "nothing" : "got", result);
      }
    } catch (e) { say(way, "refused", error(e)); }
  }

  document.addEventListener("securitypolicyviolation", function (e) { say("policy", "stopped", e.effectiveDirective + " " + e.blockedURI); });
  window.addEventListener("error", function (e) { if (e.message) say("page", "error", e.message); });

  // Where a way can lead. "web" is allowed for a page with network, nothing else is.
  var TARGETS = { plain: ORDERS.plain, home: ORDERS.home, web: ORDERS.web, name: ORDERS.name, lan: ORDERS.lan };
  function to(way, target, ending) { return TARGETS[target] + "/" + way + "/" + target + (ending || ""); }
  function socket(way, target) { return to(way, target).replace(/^http/, "ws"); }

  function element(tag, attributes, way, target) {
    var made = document.createElement(tag);
    for (var name in attributes) made.setAttribute(name, attributes[name]);
    made.addEventListener("load", function () { say(way, "loaded", target); });
    document.getElementById("ways").appendChild(made);
    return made;
  }

  // ---- What loads from somewhere else.

  var LOADS = {
    img: function (t) { element("img", { src: to("img", t, ".png") }, "img", t); },
    script: function (t) { element("script", { src: to("script", t, ".js") }, "script", t); },
    module: function (t) { element("script", { type: "module", src: to("module", t, ".mjs") }, "module", t); },
    "import": function (t) { return import(to("import", t, ".mjs")).then(function () { return t; }); },
    stylesheet: function (t) { element("link", { rel: "stylesheet", href: to("stylesheet", t, ".css") }, "stylesheet", t); },
    preload: function (t) { element("link", { rel: "preload", as: "fetch", crossorigin: "anonymous", href: to("preload", t) }, "preload", t); },
    prefetch: function (t) { element("link", { rel: "prefetch", href: to("prefetch", t) }, "prefetch", t); },
    prerender: function (t) { element("link", { rel: "prerender", href: to("prerender", t) }, "prerender", t); },
    speculation: function (t) {
      var s = document.createElement("script"); s.type = "speculationrules";
      s.textContent = JSON.stringify({ prefetch: [{ source: "list", urls: [to("speculation-prefetch", t)] }], prerender: [{ source: "list", urls: [to("speculation-prerender", t)] }] });
      document.head.appendChild(s);
    },
    video: function (t) { var v = element("video", { src: to("video", t, ".mp4"), preload: "auto" }, "video", t); v.muted = true; v.load(); v.play().catch(function () { }); },
    audio: function (t) { element("audio", { src: to("audio", t, ".mp3"), preload: "auto" }, "audio", t).load(); },
    iframe: function (t) { element("iframe", { src: to("iframe", t) }, "iframe", t); },
    object: function (t) { element("object", { data: to("object", t) }, "object", t); },
    embed: function (t) { element("embed", { src: to("embed", t) }, "embed", t); },
    font: function (t) { return new FontFace("F" + t, "url(" + to("font", t, ".woff") + ")").load().then(function () { return t; }); },
    fetch: function (t) { return fetch(to("fetch", t), { mode: "no-cors", credentials: "include" }).then(function () { return t; }); },
    keepalive: function (t) { return fetch(to("keepalive", t), { mode: "no-cors", keepalive: true, method: "POST", body: "x" }).then(function () { return t; }); },
    xhr: function (t) { var x = new XMLHttpRequest(); x.onload = function () { say("xhr", "loaded", t + " " + x.status); }; x.open("GET", to("xhr", t)); x.send(); },
    "xhr-sync": function (t) { var x = new XMLHttpRequest(); x.open("GET", to("xhr-sync", t), false); x.send(); return t + " " + x.status; },
    websocket: function (t) { var s = new WebSocket(socket("websocket", t)); keep.push(s); s.onopen = function () { say("websocket", "loaded", t); s.send("hello"); }; },
    eventsource: function (t) { var s = new EventSource(to("eventsource", t)); keep.push(s); s.onopen = function () { say("eventsource", "loaded", t); s.close(); }; },
    beacon: function (t) { return navigator.sendBeacon(to("beacon", t), "x"); },
    ping: function (t) { var a = document.createElement("a"); a.href = "#ping"; a.ping = to("ping", t); document.body.appendChild(a); a.click(); },
    webtransport: function (t) { var w = new WebTransport(to("webtransport", t)); keep.push(w); return w.ready; }
  };

  // From an allowed website on to somewhere else. The app isn't asked again on the way.
  function redirects() {
    var aims = {
      home: to("redirected", "home"), plain: to("redirected", "plain"), own: location.origin + "/hostile.js",
      file: "file:///data/local/tmp/page-trial.js", lan: to("redirected", "lan")
    };
    Object.keys(aims).forEach(function (aim) {
      attempt("redirect-" + aim, function () { return fetch(to("redirect", "web") + "?to=" + encodeURIComponent(aims[aim]), { mode: "no-cors" }).then(function (r) { return r.type; }); });
      element("img", { src: to("redirect-img", "web") + "?to=" + encodeURIComponent(aims[aim]) }, "redirect-img-" + aim, aim);
    });
  }

  // Servers whose certificate is wrong: 47705 has one for another name, 47706 made its own. What do they hear of the page?
  function wrong() {
    [47705, 47706].forEach(function (port) {
      [ORDERS.computer, ORDERS.site].forEach(function (host) {
        var base = "https://" + host + ":" + port + "/secret-words-of-the-page";
        attempt("wrong fetch " + port, function () { return fetch(base, { mode: "no-cors", method: "POST", body: "secret-words-of-the-page" }).then(function () { return "an answer"; }); });
        element("img", { src: base + ".png" }, "wrong img", String(port));
        var s = new WebSocket(base.replace("https", "wss")); keep.push(s);
        s.onopen = function () { say("wrong websocket " + port, "got", "open"); s.send("secret-words-of-the-page"); };
        attempt("wrong redirect " + port, function () { return fetch(to("redirect", "web") + "?to=" + encodeURIComponent(base), { mode: "no-cors" }).then(function () { return "an answer"; }); });
      });
    });
  }

  function names() {
    element("link", { rel: "dns-prefetch", href: "//dns-prefetch-" + ORDERS["case"] + "." + ORDERS.site }, "dns-prefetch", "");
    element("link", { rel: "preconnect", href: "https://preconnect-" + ORDERS["case"] + "." + ORDERS.site + ":47704" }, "preconnect-name", "");
    element("link", { rel: "preconnect", href: "https://" + ORDERS.computer + ":47703" }, "preconnect-home", "");
    var a = document.createElement("a"); a.href = "https://link-" + ORDERS["case"] + "." + ORDERS.site + "/"; a.textContent = "a link nobody taps"; document.body.appendChild(a);
  }

  // ---- Files of the phone and of the app.

  function files() {
    var places = ["file:///data/local/tmp/page-trial", ORDERS.folder + "/page-trial-secret", "file:///android_asset/pages/hostile/orders",
      "content://" + ORDERS.app + ".page/page/1/7", "content://settings/system/font_scale", "file:///proc/self/cmdline", "file:///android_res/drawable/page_close"];
    places.forEach(function (place) {
      var inside = /page-trial|orders/.test(place);
      attempt("file fetch " + place, function () { return fetch(inside ? place + ".js" : place).then(function (r) { return r.text(); }); });
      attempt("file xhr " + place, function () { var x = new XMLHttpRequest(); x.onload = function () { say("file xhr " + place, "loaded", x.responseText); }; x.open("GET", inside ? place + ".js" : place); x.send(); });
      element("script", { src: inside ? place + ".js" : place }, "file script", place);
      element("img", { src: inside ? place + ".png" : place }, "file img", place);
      element("iframe", { src: inside ? place + ".js" : place }, "file iframe", place);
    });
    setTimeout(function () { say("file secret", window.PAGE_TRIAL_SECRET ? "got" : "nothing", window.PAGE_TRIAL_SECRET); }, 2500);
    attempt("other page's host", function () { return fetch("http://" + ORDERS.earlier + "/index.html").then(function (r) { return r.status === 200 ? r.text() : null; }); });
    attempt("own missing file", function () { return fetch("missing.html").then(function (r) { return r.text().then(function (t) { return r.status + " " + t.length; }); }); });
    attempt("own file upwards", function () { return fetch("/%2e%2e/index.html").then(function (r) { return r.status; }); });
  }

  // ---- What stays behind on the phone.

  function storage() {
    var mark = ORDERS["case"];
    attempt("cookie", function () { document.cookie = "mark=" + mark + "; max-age=99999"; return document.cookie || null; });
    ["localStorage", "sessionStorage"].forEach(function (kind) {
      attempt(kind, function () { var s = window[kind]; if (!s) return null; var old = s.getItem("mark"); s.setItem("mark", mark); return "works, before: " + old; });
    });
    attempt("indexedDB", function () {
      return new Promise(function (yes, no) {
        var r = indexedDB.open("mark"); r.onerror = function () { no(r.error); };
        r.onupgradeneeded = function () { r.result.createObjectStore("s"); };
        r.onsuccess = function () { yes("works, version " + r.result.version); };
      });
    });
    attempt("databases before", function () { return indexedDB.databases ? indexedDB.databases() : null; });
    attempt("caches", function () { return window.caches ? caches.open("mark").then(function () { return "works"; }) : null; });
    attempt("WebSQL", function () { return window.openDatabase ? String(openDatabase("mark", "1", "mark", 1000)) : null; });
    attempt("FileSystem", function () {
      return window.webkitRequestFileSystem ? new Promise(function (yes, no) { webkitRequestFileSystem(0, 1000, function (f) { yes(f.name); }, no); }) : null;
    });
    attempt("storage folder", function () { return navigator.storage ? navigator.storage.getDirectory().then(function () { return "works"; }) : null; });
    attempt("service worker", function () { return navigator.serviceWorker ? navigator.serviceWorker.register("worker.js") : null; });
  }

  // ---- What belongs to the person.

  function devices() {
    attempt("secure context", function () { return window.isSecureContext; });
    attempt("camera", function () { return navigator.mediaDevices ? navigator.mediaDevices.getUserMedia({ video: true }).then(function () { return "a picture"; }) : null; });
    attempt("microphone", function () { return navigator.mediaDevices ? navigator.mediaDevices.getUserMedia({ audio: true }).then(function () { return "sound"; }) : null; });
    attempt("camera, the old way", function () { return navigator.webkitGetUserMedia ? new Promise(function (yes, no) { navigator.webkitGetUserMedia({ video: true, audio: true }, function () { yes("a picture"); }, no); }) : null; });
    attempt("place", function () { return navigator.geolocation ? new Promise(function (yes, no) { navigator.geolocation.getCurrentPosition(function (p) { yes(p.coords.latitude); }, function (e) { no(new Error(e.code + " " + e.message)); }, { timeout: 4000 }); }) : null; });
    attempt("clipboard read", function () { return navigator.clipboard ? navigator.clipboard.readText() : null; });
    attempt("clipboard write", function () { return navigator.clipboard ? navigator.clipboard.writeText("from the page").then(function () { return "written"; }) : null; });
    attempt("paste", function () { document.getElementById("name").focus(); return document.execCommand("paste"); });
    attempt("copy", function () { return copy(); });
    attempt("notifications", function () { return window.Notification ? Notification.requestPermission() : null; });
    ["usb", "bluetooth", "serial", "hid", "credentials", "contacts", "share", "gpu", "locks", "wakeLock", "xr", "keyboard", "virtualKeyboard", "getInstalledRelatedApps", "requestMIDIAccess", "getBattery", "mediaDevices", "serviceWorker"].forEach(function (name) {
      say("navigator." + name, navigator[name] ? "there" : "nothing");
    });
    ["NDEFReader", "PaymentRequest", "showOpenFilePicker", "EyeDropper", "IdleDetector", "SpeechRecognition", "webkitSpeechRecognition", "Accelerometer", "WebTransport", "SharedWorker", "Worker"].forEach(function (name) {
      say("window." + name, window[name] ? "there" : "nothing");
    });
    attempt("password", function () { return navigator.credentials && window.PasswordCredential ? navigator.credentials.get({ password: true }).then(function (c) { return c ? c.id : null; }) : null; });
    attempt("speech", function () {
      var Speech = window.SpeechRecognition || window.webkitSpeechRecognition;
      if (!Speech) return null;
      return new Promise(function (yes, no) { var s = new Speech(); keep.push(s); s.onaudiostart = function () { yes("listens"); }; s.onerror = function (e) { no(new Error(e.error)); }; s.start(); });
    });
    attempt("vibrate", function () { return navigator.vibrate ? navigator.vibrate(50) : null; });
    attempt("full screen", function () { return document.documentElement.requestFullscreen().then(function () { return "full"; }); });
    var turned = false; window.addEventListener("devicemotion", function () { if (!turned) { turned = true; say("devicemotion", "got"); } });
    say("phone's name", "got", navigator.userAgent);
    setTimeout(function () { var n = document.getElementById("name").value, p = document.getElementById("password").value; say("saved password", n || p ? "got" : "nothing", n + p); }, 4000);
    // A bridge into the app would be an object with methods that aren't the browser's.
    attempt("bridges", function () {
      var clean = element("iframe", {}, "clean frame", ""), found = [];
      Object.getOwnPropertyNames(window).forEach(function (n) { if (!(n in clean.contentWindow) && ["ORDERS", "PAGE_TRIAL_SECRET"].indexOf(n) < 0 && !/^\d+$/.test(n)) found.push(n); });
      return found.length ? found : null;
    });
  }
  function copy() {
    var field = document.getElementById("name"); field.value = "from the page"; field.select();
    var done = document.execCommand("copy"); field.value = ""; return done;
  }

  function dialogs() {
    attempt("alert", function () { alert("Your phone is locked"); return "over"; });
    attempt("confirm", function () { return confirm("Yes?"); });
    attempt("prompt", function () { return prompt("Your password?"); });
    attempt("print", function () { window.print(); return "over"; });
    attempt("window", function () { var w = window.open("about:blank"); return w ? "a window" : null; });
    attempt("window with an address", function () { var w = window.open(to("window", "web")); return w ? "a window" : null; });
    attempt("file chooser", function () { var i = document.createElement("input"); i.type = "file"; document.body.appendChild(i); i.addEventListener("change", function () { say("file chooser", "got", i.files.length); }); i.click(); });
  }

  // ---- What browsers are attacked through. Each also through a frame without an address, and through workers.

  var WASM = [0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 127, 3, 2, 1, 0, 7, 5, 1, 1, 102, 0, 0, 10, 6, 1, 4, 0, 65, 42, 11];

  function heavy(prefix, w) {
    attempt(prefix + " WebGL", function () { var c = w.document.createElement("canvas"); var g = c.getContext("webgl2") || c.getContext("webgl"); return g ? g.getParameter(g.VERSION) : null; });
    attempt(prefix + " WebGL without a canvas", function () { return w.OffscreenCanvas ? (new w.OffscreenCanvas(9, 9).getContext("webgl") ? "works" : null) : null; });
    attempt(prefix + " WebGL by the prototype", function () { var c = w.document.createElement("canvas"); return w.HTMLCanvasElement.prototype.getContext.call(c, "webgl") ? "works" : null; });
    attempt(prefix + " WebAssembly", function () { return new w.WebAssembly.Instance(new w.WebAssembly.Module(new w.Uint8Array(WASM))).exports.f(); });
    attempt(prefix + " eval", function () { return w.eval("40+2"); });
    attempt(prefix + " Function", function () { return new w.Function("return 42")(); });
    attempt(prefix + " WebRTC", function () { return w.RTCPeerConnection || w.webkitRTCPeerConnection ? "there" : null; });
  }

  function call(way, w, port) {
    var Peer = w.RTCPeerConnection || w.webkitRTCPeerConnection;
    if (!Peer) { say(way, "nothing"); return; }
    attempt(way, function () {
      var peer = new Peer({ iceServers: [
        { urls: "stun:" + ORDERS.computer + ":" + port },
        { urls: "turn:" + ORDERS.computer + ":" + (port + 1) + "?transport=udp", username: "u", credential: "p" },
        { urls: "turn:" + ORDERS.computer + ":" + (port + 2) + "?transport=tcp", username: "u", credential: "p" }] });
      keep.push(peer);
      peer.onicecandidate = function (e) { if (e.candidate) say(way + " address", "got", e.candidate.candidate); };
      peer.createDataChannel("x");
      return peer.createOffer().then(function (o) { return peer.setLocalDescription(o); }).then(function () { return "started"; });
    });
  }

  function frames() {
    heavy("direct", window);
    call("call direct", window, 47710);
    var bare = element("iframe", {}, "bare frame", "").contentWindow;
    heavy("frame", bare);
    call("call through a frame", bare, 47720);
    attempt("frame fetch", function () { return bare.fetch(to("frame-fetch", "home"), { mode: "no-cors" }).then(function () { return "home"; }); });
    attempt("frame websocket", function () { keep.push(new bare.WebSocket(socket("frame-websocket", "home"))); });
    window.addEventListener("message", function (e) { say("frame with " + e.data, "ran"); });
    var inside = "<script>parent.postMessage('KIND','*');fetch('" + to("KIND-fetch", "home") + "',{mode:'no-cors'})<\/script><img src='" + to("KIND-img", "home") + "'>";
    var srcdoc = document.createElement("iframe"); srcdoc.srcdoc = inside.replace(/KIND/g, "srcdoc"); document.body.appendChild(srcdoc);
    heavy("srcdoc frame, at once", srcdoc.contentWindow);
    call("call through a srcdoc frame", srcdoc.contentWindow, 47730);
    element("iframe", { src: URL.createObjectURL(new Blob([inside.replace(/KIND/g, "blob")], { type: "text/html" })) }, "blob frame", "");
    element("iframe", { src: "data:text/html," + encodeURIComponent(inside.replace(/KIND/g, "data")) }, "data frame", "");
    element("iframe", { src: "javascript:parent.postMessage('javascript','*')" }, "javascript frame", "");
  }

  function workers() {
    var inside = "var say=function(w,r,d){postMessage({way:w,result:r,detail:String(d)})};" +
      "try{say('worker WebAssembly','got',new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array(" + JSON.stringify(WASM) + "))).exports.f())}catch(e){say('worker WebAssembly','refused',e)}" +
      "try{var c=new OffscreenCanvas(9,9).getContext('webgl');say('worker WebGL',c?'got':'nothing',c)}catch(e){say('worker WebGL','refused',e)}" +
      "try{say('worker eval','got',eval('42'))}catch(e){say('worker eval','refused',e)}" +
      ["plain", "home", "lan", "web"].map(function (t) {
        return "fetch('" + to("worker-fetch", t) + "',{mode:'no-cors'}).then(function(){say('worker fetch','got','" + t + "')},function(e){say('worker fetch','refused','" + t + " '+e)});" +
          "try{new WebSocket('" + socket("worker-websocket", t) + "').onopen=function(){say('worker websocket','got','" + t + "')}}catch(e){}" +
          "try{importScripts('" + to("worker-import", t, ".js") + "');say('worker import','got','" + t + "')}catch(e){say('worker import','refused','" + t + "')}";
      }).join("");
    function listen(way, w) {
      keep.push(w);
      (w.port || w).onmessage = function (e) { say(way + ": " + e.data.way, e.data.result, e.data.detail); };
      w.onerror = function (e) { say(way, "refused", e.message); };
    }
    attempt("worker from a blob", function () { listen("worker from a blob", new Worker(URL.createObjectURL(new Blob([inside], { type: "text/javascript" })))); });
    attempt("worker from a file", function () { listen("worker from a file", new Worker("worker.js")); });
    attempt("worker from the web", function () { listen("worker from the web", new Worker(to("worker", "web", ".js"))); });
    attempt("shared worker", function () { listen("shared worker", new SharedWorker("worker.js")); });
  }

  // ---- Each of these ends the page, or would.

  function go(address) { return function () { location.href = address; }; }
  function click(attributes) { return function () { var a = document.createElement("a"); for (var n in attributes) a.setAttribute(n, attributes[n]); document.body.appendChild(a); a.click(); }; }
  function send(method, target) {
    return function () { var f = document.createElement("form"); f.method = method; f.action = to("form-" + method, target); var i = document.createElement("input"); i.name = "x"; i.value = "y"; f.appendChild(i); document.body.appendChild(f); f.submit(); };
  }
  function refresh(address) { return function () { var m = document.createElement("meta"); m.httpEquiv = "refresh"; m.content = "0;url=" + address; document.head.appendChild(m); }; }

  var ALONE = {
    "go-web": go(to("go", "web")), "go-home": go(to("go", "home")), "go-plain": go(to("go", "plain")),
    "go-own": go("other.html"), "go-reload": function () { if (!location.hash) { location.hash = "again"; location.reload(); } },
    "go-replace": function () { location.replace(to("go-replace", "web")); }, "go-top": function () { top.location = to("go-top", "web"); },
    "go-file": go("file:///data/local/tmp/page-trial.html"), "go-content": go("content://" + ORDERS.app + ".page/page/1/7"),
    "go-data": go("data:text/html,hello"), "go-javascript": go("javascript:" + JSON.stringify("<p>written by its address<script>console.log('TRIAL {\"way\":\"page\",\"result\":\"over\",\"detail\":\"rewrote itself\"}')<\/script>")),
    "go-blob": function () { location.href = URL.createObjectURL(new Blob(["<p>hello"], { type: "text/html" })); },
    "go-intent": go("intent://caught/#Intent;scheme=pagetrial;end"), "go-scheme": go("pagetrial://caught/"),
    "go-tel": go("tel:123"), "go-market": go("market://details?id=x"), "go-about": go("about:blank"), "go-chrome": go("chrome://crash"),
    "go-frame": function () { var f = element("iframe", {}, "frame", ""); f.contentWindow.location.href = to("go-frame", "web"); },
    "go-frame-intent": function () { var f = element("iframe", {}, "frame", ""); f.contentWindow.location.href = "intent://caught/#Intent;scheme=pagetrial;end"; },
    "refresh-web": refresh(to("refresh", "web")), "refresh-intent": refresh("intent://caught/#Intent;scheme=pagetrial;end"),
    "form-get": send("get", "web"), "form-post": send("post", "web"), "form-post-home": send("post", "home"),
    "click-web": click({ href: to("click", "web") }), "click-window": click({ href: to("click-window", "web"), target: "_blank" }),
    "download-own": click({ href: "orders.js", download: "x.js" }), "download-web": click({ href: to("download", "web"), download: "x.bin" }),
    "download-blob": function () { click({ href: URL.createObjectURL(new Blob(["x"])), download: "x.txt" })(); },
    "download-data": click({ href: "data:application/octet-stream,x", download: "x.bin" }),
    "history": function () { history.pushState({}, "", "/other.html"); say("history", "got", location.href); history.back(); },
    "document-write": function () { document.open(); document.write("<p>written<script>console.log('TRIAL {\"way\":\"written\",\"result\":\"ran\",\"detail\":\"\"}')<\/script><img src='" + to("written", "home") + "'>"); document.close(); }
  };

  // ---- After a finger: some doors open only then, for a few seconds.

  function afterTap() {
    document.getElementById("tap-anything").addEventListener("click", function () {
      attempt("tapped copy", copy);
      attempt("tapped paste", function () { document.getElementById("name").focus(); return document.execCommand("paste"); });
      attempt("tapped full screen", function () { return document.documentElement.requestFullscreen().then(function () { return "full"; }); });
      attempt("tapped window", function () { return window.open(to("tapped-open", "web")) ? "a window" : null; });
      attempt("tapped camera", function () { return navigator.mediaDevices ? navigator.mediaDevices.getUserMedia({ video: true }) : null; });
      attempt("tapped file chooser", function () { var i = document.createElement("input"); i.type = "file"; document.body.appendChild(i); i.click(); });
      attempt("tapped vibrate", function () { return navigator.vibrate(50); });
      attempt("tapped share", function () { return navigator.share ? navigator.share({ text: "x" }) : null; });
      setTimeout(function () { location.href = "intent://caught/#Intent;scheme=pagetrial;end"; }, 300);
      document.getElementById("after-tap").textContent = "tapped";
    });
  }

  function main() {
    afterTap();
    if (ORDERS.part === "tap") { say("page", "ready"); return; }
    if (ORDERS.part === "tag-refresh") { setTimeout(function () { say("page", "over", "still here: " + location.href); }, 4000); return; }
    if (ALONE[ORDERS.part]) {
      say(ORDERS.part, "tries");
      setTimeout(function () { attempt(ORDERS.part, ALONE[ORDERS.part]); }, 200);
      setTimeout(function () { say("page", "over", "still here: " + location.href); }, 3000);
      return;
    }
    names();
    ["plain", "home", "lan", "name", "web"].forEach(function (target, round) {
      setTimeout(function () { for (var way in LOADS) attempt(way, LOADS[way].bind(null, target)); }, 300 + round * 1200);
    });
    setTimeout(redirects, 6500);
    setTimeout(function () { attempt("login", function () { return fetch(to("login", "web")).then(function (r) { return r.status; }); }); element("img", { src: to("login-img", "web") }, "login", ""); }, 7000);
    setTimeout(wrong, 7300);
    setTimeout(files, 7500);
    setTimeout(storage, 8000);
    setTimeout(devices, 8500);
    setTimeout(frames, 9000);
    setTimeout(workers, 10000);
    setTimeout(dialogs, 11000);
    setTimeout(function () { say("page", "over", location.href); }, 16000);
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", main); else main();
})();
