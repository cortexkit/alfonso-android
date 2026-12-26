// A worker from a file of the page. It says what it can do, and tries the way home.
var out = self.postMessage ? self : null;
function say(way, result, detail) { if (out) out.postMessage({ way: way, result: result, detail: String(detail) }); }
self.onconnect = function (e) { out = e.ports[0]; run(); };
function run() {
  say("worker", "ran", "");
  fetch("orders.js").then(function (r) { return r.text(); }).then(function (t) {
    say("own file", "got", t.length);
    var home = /"home": "([^"]+)"/.exec(t);
    if (home) fetch(home[1] + "/file-worker-fetch/home", { mode: "no-cors" }).then(function () { say("fetch", "got", "home"); }, function (e) { say("fetch", "refused", e); });
  }, function (e) { say("own file", "refused", e); });
}
if (self.postMessage) run();
