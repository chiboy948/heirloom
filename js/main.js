/* Heirloom — interactive will builder.
   Everything here runs client-side. Nothing is sent anywhere:
   no wallet is connected, no contract is deployed, no funds move.
   This page is a planning tool. */
(function () {
  "use strict";

  var GRACE_DAYS = 30;
  var ADDRESS_RE = /^G[A-Z2-7]{55}$/;
  var STORAGE_KEY = "heirloom-last-checkin";

  var beneficiaries = [];
  var checkinDays = 90;
  var lastCheckin = loadLastCheckin();

  /* ---------- helpers ---------- */
  function $(id) { return document.getElementById(id); }

  function fmtDate(date) {
    return date.toLocaleDateString("en-US", {
      weekday: "long", year: "numeric", month: "long", day: "numeric"
    });
  }

  function fmtAmount(n) {
    return n.toLocaleString("en-US", { maximumFractionDigits: 2 });
  }

  function addDays(date, days) {
    var d = new Date(date.getTime());
    d.setDate(d.getDate() + days);
    return d;
  }

  function shortAddr(addr) {
    return addr.slice(0, 6) + "…" + addr.slice(-6);
  }

  function todayStart() {
    var d = new Date();
    d.setHours(0, 0, 0, 0);
    return d;
  }

  function loadLastCheckin() {
    try {
      var raw = window.localStorage.getItem(STORAGE_KEY);
      if (raw) {
        var d = new Date(raw);
        if (!isNaN(d.getTime())) return d;
      }
    } catch (e) { /* storage unavailable — demo keeps in-memory state only */ }
    return todayStart();
  }

  function saveLastCheckin() {
    try { window.localStorage.setItem(STORAGE_KEY, lastCheckin.toISOString()); }
    catch (e) { /* ignore */ }
  }

  function showErr(el, msg) {
    if (!msg) { el.hidden = true; el.textContent = ""; return; }
    el.hidden = false;
    el.textContent = msg;
  }

  /* ---------- beneficiaries ---------- */
  function totalShares() {
    return beneficiaries.reduce(function (sum, b) { return sum + b.share; }, 0);
  }

  function renderBeneficiaries() {
    var list = $("beneficiaryList");
    list.innerHTML = "";
    beneficiaries.forEach(function (b, i) {
      var row = document.createElement("div");
      row.className = "ben-row";

      var info = document.createElement("div");
      var name = document.createElement("div");
      name.className = "ben-name";
      name.textContent = b.name;
      var addr = document.createElement("div");
      addr.className = "ben-addr";
      addr.textContent = shortAddr(b.address);
      addr.title = b.address;
      info.appendChild(name);
      info.appendChild(addr);

      var share = document.createElement("span");
      share.className = "ben-share";
      share.textContent = b.share + "%";

      var remove = document.createElement("button");
      remove.type = "button";
      remove.className = "ben-remove";
      remove.textContent = "Remove";
      remove.setAttribute("aria-label", "Remove " + b.name);
      remove.addEventListener("click", function () {
        beneficiaries.splice(i, 1);
        renderBeneficiaries();
        renderTotal();
        hideSummary();
      });

      row.appendChild(info);
      row.appendChild(share);
      row.appendChild(remove);
      list.appendChild(row);
    });
  }

  function renderTotal() {
    var total = totalShares();
    var row = $("totalRow");
    var state = $("totalState");
    $("totalShares").textContent = String(total);
    row.classList.remove("is-ok", "is-bad");
    if (beneficiaries.length === 0) {
      state.textContent = "— add beneficiaries to reach 100%";
    } else if (total === 100) {
      row.classList.add("is-ok");
      state.textContent = "✓ Shares total 100% — ready to generate";
    } else if (total < 100) {
      row.classList.add("is-bad");
      state.textContent = "— " + (100 - total) + "% still to assign";
    } else {
      row.classList.add("is-bad");
      state.textContent = "— " + (total - 100) + "% over 100% — reduce a share";
    }
  }

  function addBeneficiary() {
    var nameInput = $("benName");
    var addrInput = $("benAddress");
    var shareInput = $("benShare");
    var err = $("addBenErr");
    [nameInput, addrInput, shareInput].forEach(function (el) { el.classList.remove("input-err"); });

    var name = nameInput.value.trim();
    var address = addrInput.value.trim().toUpperCase();
    var share = parseInt(shareInput.value, 10);

    if (!name) {
      showErr(err, "Please enter the beneficiary’s name.");
      nameInput.classList.add("input-err"); nameInput.focus(); return;
    }
    if (!ADDRESS_RE.test(address)) {
      showErr(err, "That doesn’t look like a Stellar address — it should start with G and be 56 characters long.");
      addrInput.classList.add("input-err"); addrInput.focus(); return;
    }
    if (beneficiaries.some(function (b) { return b.address === address; })) {
      showErr(err, "That address is already listed as a beneficiary.");
      addrInput.classList.add("input-err"); addrInput.focus(); return;
    }
    if (isNaN(share) || share < 1 || share > 100) {
      showErr(err, "Please enter a share between 1% and 100%.");
      shareInput.classList.add("input-err"); shareInput.focus(); return;
    }

    beneficiaries.push({ name: name, address: address, share: share });
    showErr(err, null);
    nameInput.value = ""; addrInput.value = ""; shareInput.value = "";
    renderBeneficiaries();
    renderTotal();
    hideSummary();
    nameInput.focus();
  }

  /* ---------- summary ---------- */
  function hideSummary() {
    $("summaryEmpty").hidden = false;
    $("summaryBody").hidden = true;
  }

  function computeDates() {
    var due = addDays(lastCheckin, checkinDays);
    var graceEnds = addDays(due, GRACE_DAYS);
    return { due: due, graceEnds: graceEnds };
  }

  function renderTimeline() {
    var dates = computeDates();
    var list = $("timelineList");
    list.innerHTML = "";
    var items = [
      { cls: "", title: "Last check-in — " + fmtDate(lastCheckin),
        text: "You confirmed you’re here. The will waits patiently." },
      { cls: "", title: "Next check-in due — " + fmtDate(dates.due),
        text: "Check in by this date to reset the clock. That’s " + checkinDays + " days after your last check-in." },
      { cls: "tl-warn", title: "Grace period ends — " + fmtDate(dates.graceEnds),
        text: "If you haven’t checked in, a " + GRACE_DAYS + "-day grace period runs after the due date — for travel, illness, or simply being offline." },
      { cls: "tl-final", title: "Distribution — from " + fmtDate(dates.graceEnds),
        text: "After the grace period, anyone may call distribute() and the contract sends each beneficiary their share, exactly as set out below." }
    ];
    items.forEach(function (item) {
      var li = document.createElement("li");
      if (item.cls) li.className = item.cls;
      var strong = document.createElement("strong");
      strong.textContent = item.title;
      var span = document.createElement("span");
      span.textContent = item.text;
      li.appendChild(strong);
      li.appendChild(span);
      list.appendChild(li);
    });
    $("lastCheckin").textContent = fmtDate(lastCheckin);
    $("nextDue").textContent = fmtDate(dates.due);
  }

  function generateSummary() {
    var err = $("generateErr");
    if (beneficiaries.length === 0) {
      showErr(err, "Add at least one beneficiary first.");
      return;
    }
    var total = totalShares();
    if (total !== 100) {
      showErr(err, "Shares must total exactly 100% before a summary can be generated — they currently total " + total + "%.");
      return;
    }
    var value = parseFloat($("estateValue").value);
    if (isNaN(value) || value < 0) {
      showErr(err, "Please enter an estimated estate value of 0 or more.");
      $("estateValue").focus();
      return;
    }
    showErr(err, null);

    var asset = $("estateAsset").value;
    var dates = computeDates();
    $("summaryIntro").textContent =
      "If your will were distributed today, your estimated estate of " +
      fmtAmount(value) + " " + asset + " would be shared out as follows. " +
      "Your next check-in is due " + fmtDate(dates.due) + ".";

    var tbody = $("summaryRows");
    tbody.innerHTML = "";
    beneficiaries.forEach(function (b) {
      var tr = document.createElement("tr");
      var tdName = document.createElement("td");
      tdName.textContent = b.name;
      var addr = document.createElement("span");
      addr.className = "addr-cell";
      addr.textContent = shortAddr(b.address);
      addr.title = b.address;
      tdName.appendChild(addr);
      var tdShare = document.createElement("td");
      tdShare.textContent = b.share + "%";
      var tdAmt = document.createElement("td");
      tdAmt.textContent = fmtAmount(value * b.share / 100) + " " + asset;
      tr.appendChild(tdName);
      tr.appendChild(tdShare);
      tr.appendChild(tdAmt);
      tbody.appendChild(tr);
    });

    renderTimeline();
    $("summaryEmpty").hidden = true;
    $("summaryBody").hidden = false;
    $("summaryCard").scrollIntoView({ behavior: "smooth", block: "nearest" });
  }

  function checkInNow() {
    lastCheckin = todayStart();
    saveLastCheckin();
    renderTimeline();
    renderHeroDue();
    $("checkinNote").textContent =
      "Checked in just now (" + fmtDate(lastCheckin) + "). The countdown restarts from today — your next check-in is due " +
      fmtDate(computeDates().due) + ".";
  }

  /* ---------- hero example card ---------- */
  function renderHeroDue() {
    var el = $("heroDueDate");
    if (el) el.textContent = fmtDate(addDays(todayStart(), 90));
  }

  /* ---------- wire up ---------- */
  $("addBenBtn").addEventListener("click", addBeneficiary);
  [$("benName"), $("benAddress"), $("benShare")].forEach(function (el) {
    el.addEventListener("keydown", function (e) {
      if (e.key === "Enter") { e.preventDefault(); addBeneficiary(); }
    });
  });
  $("generateBtn").addEventListener("click", generateSummary);
  $("checkinBtn").addEventListener("click", checkInNow);

  document.querySelectorAll(".period-pills .pill").forEach(function (pill) {
    pill.addEventListener("click", function () {
      document.querySelectorAll(".period-pills .pill").forEach(function (p) { p.classList.remove("active"); });
      pill.classList.add("active");
      checkinDays = parseInt(pill.getAttribute("data-days"), 10);
      if (!$("summaryBody").hidden) { renderTimeline(); }
    });
  });

  renderBeneficiaries();
  renderTotal();
  renderHeroDue();
})();
