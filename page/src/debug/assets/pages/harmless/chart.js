// Draws a chart as pages of Fonsos do, and says to its console what of a normal page works here.
(function () {
  "use strict";
  function say(way, result, detail) { console.log("TRIAL " + JSON.stringify({ way: way, result: result, detail: String(detail) })); }
  var c = document.getElementById("chart").getContext("2d");
  [["Mon", 62], ["Tue", 48], ["Wed", 71], ["Thu", 66], ["Fri", 93], ["Sat", 148], ["Sun", 131]].forEach(function (day, i) {
    c.fillStyle = i < 5 ? "#2f6f7a" : "#c8632d";
    c.fillRect(20 + i * 88, 260 - day[1] * 1.5, 60, day[1] * 1.5);
    c.fillStyle = "#1c1b19"; c.font = "22px sans-serif"; c.fillText(day[0], 28 + i * 88, 290);
  });
  var drawn = c.getImageData(30, 240, 1, 1).data;
  say("chart", drawn[0] === 0x2f && drawn[1] === 0x6f ? "works" : "broken", drawn);
  var times = Number(window.localStorage.getItem("times") || 0) + 1;
  localStorage.setItem("times", times);
  document.getElementById("times").textContent = times;
  say("localStorage", localStorage.getItem("times") === String(times) ? "works" : "broken", times);
  window.addEventListener("hashchange", function () { say("link within the page", window.scrollY > 0 ? "works" : "broken", location.hash + " at " + Math.round(window.scrollY)); });
  window.addEventListener("load", function () {
    var picture = document.getElementById("picture");
    say("picture", picture.naturalWidth === 64 ? "works" : "broken", picture.naturalWidth);
    say("width", "is", window.innerWidth + " of " + screen.width);
    document.fonts.load("17px Walk").then(function (f) { say("font", f.length === 1 && f[0].status === "loaded" ? "works" : "broken", f.length); say("page", "over", ""); }, function (e) { say("font", "broken", e); say("page", "over", ""); });
  });
})();
