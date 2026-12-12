(function () {
  'use strict';

  var LATEST_DOWNLOAD_BASE = 'https://github.com/efeartn/kTap/releases/latest/download/';
  var CURRENT_VERSION = 'v1.1.1';

  /* ------------------------------------------------------------------ *
   * 1. OS Auto-Detection & Hero CTA
   * ------------------------------------------------------------------ */
  function detectPlatformKey() {
    var ua = (navigator.userAgent || '').toLowerCase();
    var plat = (navigator.platform || '').toLowerCase();
    if (ua.indexOf('mac') !== -1 || plat.indexOf('mac') !== -1) {
      return 'macos';
    }
    if (ua.indexOf('linux') !== -1 || plat.indexOf('linux') !== -1) {
      return 'linux';
    }
    return 'windows';
  }

  function applyHeroPlatform(versionTag) {
    var btn = document.getElementById('hero-download-btn');
    var label = document.getElementById('hero-download-label');
    var meta = document.getElementById('hero-download-meta');
    if (!btn || !label || !meta) {
      return;
    }

    var os = detectPlatformKey();
    if (os === 'macos') {
      btn.href = LATEST_DOWNLOAD_BASE + 'kTap-macOS-arm64';
      label.textContent = 'Download for macOS';
      meta.textContent = versionTag + ' \u00b7 Apple Silicon Binary \u00b7 Free & Open Source';
    } else if (os === 'linux') {
      btn.href = LATEST_DOWNLOAD_BASE + 'kTap-Linux-x64';
      label.textContent = 'Download for Linux';
      meta.textContent = versionTag + ' \u00b7 Standalone ELF (x64) \u00b7 Wayland & X11';
    } else {
      btn.href = LATEST_DOWNLOAD_BASE + 'kTap-Setup-Windows-x64.exe';
      label.textContent = 'Download for Windows';
      meta.textContent = versionTag + ' \u00b7 Setup Installer (.exe) \u00b7 Free & Open Source';
    }
  }

  function refreshLatestVersionFromGitHub() {
    if (!window.fetch || !window.AbortController) {
      return;
    }
    var controller = new AbortController();
    var timer = window.setTimeout(function () {
      controller.abort();
    }, 3500);

    fetch('https://api.github.com/repos/efeartn/kTap/releases/latest', {
      signal: controller.signal,
      headers: { Accept: 'application/vnd.github+json' }
    })
      .then(function (res) {
        window.clearTimeout(timer);
        if (!res.ok) {
          throw new Error('HTTP ' + res.status);
        }
        return res.json();
      })
      .then(function (data) {
        if (!data || typeof data.tag_name !== 'string') {
          return;
        }
        var tag = data.tag_name.indexOf('v') === 0 ? data.tag_name : 'v' + data.tag_name;
        CURRENT_VERSION = tag;
        var navVer = document.getElementById('nav-version');
        var dlVer = document.getElementById('download-version');
        if (navVer) {
          navVer.textContent = tag;
        }
        if (dlVer) {
          dlVer.textContent = tag;
        }
        applyHeroPlatform(tag);
      })
      .catch(function () {
        window.clearTimeout(timer);
      });
  }

  /* ------------------------------------------------------------------ *
   * 2. Mobile Menu Toggle
   * ------------------------------------------------------------------ */
  function initMobileMenu() {
    var toggle = document.getElementById('mobile-nav-toggle');
    var menu = document.getElementById('mobile-menu');
    if (!toggle || !menu) {
      return;
    }

    toggle.addEventListener('click', function () {
      var expanded = toggle.getAttribute('aria-expanded') === 'true';
      toggle.setAttribute('aria-expanded', expanded ? 'false' : 'true');
      menu.hidden = expanded;
    });

    var links = menu.querySelectorAll('a');
    for (var i = 0; i < links.length; i++) {
      links[i].addEventListener('click', function () {
        toggle.setAttribute('aria-expanded', 'false');
        menu.hidden = true;
      });
    }
  }

  /* ------------------------------------------------------------------ *
   * 3. Workspace Screenshot Switcher
   * ------------------------------------------------------------------ */
  var WORKSPACE_VIEWS = {
    studio: {
      src: 'screenshots/studio_mode.png',
      width: 1550,
      height: 1000,
      alt: 'kTap Studio Mode desktop interface showing timeline steps, DSL bar, and loop inspector',
      badge: 'Native eframe / egui',
      caption: 'Studio Mode combines a 4-card telemetry strip, filterable step cards, one-line Sequence DSL bar, and right-hand Loop, Recorder, Security, and Console tabs.',
      isHud: false
    },
    simple: {
      src: 'screenshots/simple_mode.png',
      width: 1400,
      height: 950,
      alt: 'kTap Simple Mode showing Key Repeater speed presets and Active Sequence Preview',
      badge: 'Simple Key Repeater',
      caption: 'Simple Mode focuses on fast everyday repeating: Bind Key capture, 25ms\u2013500ms presets, \u00b110% timing variance, and live synchronization with Studio Mode.',
      isHud: false
    },
    inspector: {
      src: 'screenshots/step_inspector.png',
      width: 1200,
      height: 800,
      alt: 'kTap Step Inspector modal editor with Bind Key and 3-second Pick XY capture',
      badge: 'Precision Step Editor',
      caption: 'Double-click any step or press Enter to edit key holds, wait jitter, mouse coordinates with a 3-second Pick XY countdown, or nested repeat blocks.',
      isHud: false
    },
    hud: {
      src: 'screenshots/mini_hud.png',
      width: 550,
      height: 88,
      alt: 'kTap always-on-top compact floating Mini-HUD pill showing Ready status, Start, Panic, and Expand buttons',
      badge: 'Always-on-Top Floating Pill',
      caption: 'Mini HUD collapses kTap into a lightweight floating pill over games or desktop apps with live status badges, cycle counters, F6 Start/Stop, and F12 Panic.',
      isHud: true
    },
    updater: {
      src: 'screenshots/updater_modal.png',
      width: 1200,
      height: 775,
      alt: 'kTap verified in-app GitHub Releases updater dialog',
      badge: 'HTTPS + SHA-256 Updater',
      caption: 'Built-in updater checks GitHub Releases on launch, previews release notes, and verifies binary SHA-256 checksums before swapping files cleanly.',
      isHud: false
    }
  };

  function initWorkspaceTabs() {
    var tabs = document.querySelectorAll('.tab-btn[data-view]');
    var stage = document.getElementById('workspace-stage');
    var img = document.getElementById('workspace-img');
    var badge = document.getElementById('workspace-mode-badge');
    var caption = document.getElementById('workspace-caption-text');
    if (!tabs.length || !stage || !img || !badge || !caption) {
      return;
    }

    function selectTab(btn) {
      var viewKey = btn.getAttribute('data-view');
      var view = WORKSPACE_VIEWS[viewKey];
      if (!view) {
        return;
      }

      for (var i = 0; i < tabs.length; i++) {
        var active = tabs[i] === btn;
        tabs[i].classList.toggle('is-active', active);
        tabs[i].setAttribute('aria-selected', active ? 'true' : 'false');
      }

      stage.classList.toggle('is-hud', view.isHud);
      img.src = view.src;
      img.width = view.width;
      img.height = view.height;
      img.alt = view.alt;
      badge.textContent = view.badge;
      caption.textContent = view.caption;
    }

    for (var i = 0; i < tabs.length; i++) {
      (function (index) {
        tabs[index].addEventListener('click', function () {
          selectTab(tabs[index]);
        });
        tabs[index].addEventListener('keydown', function (ev) {
          if (ev.key === 'ArrowRight') {
            ev.preventDefault();
            var next = tabs[(index + 1) % tabs.length];
            next.focus();
            selectTab(next);
          } else if (ev.key === 'ArrowLeft') {
            ev.preventDefault();
            var prev = tabs[(index - 1 + tabs.length) % tabs.length];
            prev.focus();
            selectTab(prev);
          }
        });
      })(i);
    }
  }

  /* ------------------------------------------------------------------ *
   * 4. Sequence DSL Parser & Dry-Run Simulator (mirrors src/models/dsl.rs)
   * ------------------------------------------------------------------ */
  var ACTION_PALETTE = {
    KEY: { bg: '#0E2920', fg: '#34D399', stripe: '#34D399' },
    KEYDOWN: { bg: '#0E2433', fg: '#38BDF8', stripe: '#38BDF8' },
    KEYUP: { bg: '#18202B', fg: '#94A3B8', stripe: '#94A3B8' },
    CLICK: { bg: '#0E2A26', fg: '#2DD4BF', stripe: '#2DD4BF' },
    MOVE: { bg: '#102436', fg: '#60A5FA', stripe: '#60A5FA' },
    SCROLL: { bg: '#1E1A36', fg: '#A78BFA', stripe: '#A78BFA' },
    WAIT: { bg: '#271F0E', fg: '#FBBF24', stripe: '#FBBF24' },
    REPEAT: { bg: '#2C1625', fg: '#F472B6', stripe: '#F472B6' }
  };

  var RE_WAIT = /^(?:wait|sleep|delay|pause)?\s*(\d+(?:\.\d+)?)\s*(ms|s|sec|seconds|milliseconds)?(?:\s*(?:\+-|\u00b1|~)\s*(\d+)\s*(?:ms)?)?$/i;
  var RE_PRESS = /^(?:press|tap|key|send)\s+\[?([A-Za-z0-9_+;\-=,./`\[\]\\']+)\]?(?:\s*\(\s*hold\s+(\d+)\s*ms\s*\))?$/i;
  var RE_KEYDOWN = /^(?:keydown|hold(?:\s+key(?:\s+down)?)?)\s+\[?([A-Za-z0-9_;\-=,./`\[\]\\']+)\]?$/i;
  var RE_KEYUP = /^(?:keyup|release(?:\s+key(?:\s+up)?)?)\s+\[?([A-Za-z0-9_;\-=,./`\[\]\\']+)\]?$/i;
  var RE_CLICK = /^(?:(left|right|middle|x1|x2|l|r|m)?\s*(double[\s\-]?click|dclick|click|lclick|rclick|mclick|mousedown|mouseup|button\s+down|button\s+up))(?:\s+(left|right|middle|x1|x2))?(?:\s+at\s+(?:cursor|\(\s*(-?\d+)\s*,\s*(-?\d+)\s*\)))?$/i;
  var RE_MOVE = /^(?:move(?:\s+cursor)?|cursor)\s+(?:(relative|rel|offset|to)\s+)?\(?\s*([+\-]?\d+)\s*,\s*([+\-]?\d+)\s*\)?(?:\s+(relative|rel|offset))?$/i;
  var RE_SCROLL = /^scroll(?:\s+wheel)?\s+(?:(up|down|left|right)\s*(\d+)|([+\-]?\d+))$/i;
  var RE_REPEAT = /^repeat\s+(\d+)\s*x?\s*\{\s*([\s\S]+)\s*\}$/i;

  function splitTopLevelSteps(expr) {
    var steps = [];
    var start = 0;
    var braceDepth = 0;
    var parenDepth = 0;

    for (var i = 0; i < expr.length; i++) {
      var ch = expr.charAt(i);
      if (ch === '{') {
        braceDepth++;
      } else if (ch === '}') {
        if (braceDepth === 0) {
          throw new Error("Unexpected closing '}' in expression.");
        }
        braceDepth--;
      } else if (ch === '(') {
        parenDepth++;
      } else if (ch === ')') {
        if (parenDepth === 0) {
          throw new Error("Unexpected closing ')' in expression.");
        }
        parenDepth--;
      } else if (ch === '-' && braceDepth === 0 && parenDepth === 0 && expr.charAt(i + 1) === '>') {
        var arrowTok = expr.slice(start, i).trim();
        if (arrowTok) {
          steps.push(arrowTok);
        }
        i++;
        start = i + 1;
      } else if ((ch === ';' || ch === '\n' || ch === ',') && braceDepth === 0 && parenDepth === 0) {
        var sepTok = expr.slice(start, i).trim();
        if (sepTok) {
          steps.push(sepTok);
        }
        start = i + 1;
      }
    }

    if (braceDepth !== 0 || parenDepth !== 0) {
      throw new Error("Unbalanced braces '{ }' or parentheses '( )' in expression.");
    }

    var tail = expr.slice(start).trim();
    if (tail) {
      steps.push(tail);
    }
    return steps;
  }

  function normalizeButtonLabel(raw) {
    if (!raw) {
      return 'Left';
    }
    var low = raw.toLowerCase();
    if (low === 'r' || low === 'right' || low === 'rclick') {
      return 'Right';
    }
    if (low === 'm' || low === 'middle' || low === 'mclick') {
      return 'Middle';
    }
    if (low === 'x1') {
      return 'X1';
    }
    if (low === 'x2') {
      return 'X2';
    }
    return 'Left';
  }

  function parseSingleStep(stepStr, depth) {
    if (depth > 5) {
      throw new Error('Maximum repeat nesting depth (5) exceeded.');
    }

    var repMatch = RE_REPEAT.exec(stepStr);
    if (repMatch) {
      var count = parseInt(repMatch[1], 10);
      if (isNaN(count) || count < 1 || count > 10000) {
        throw new Error('Repeat count must be between 1 and 10,000.');
      }
      var inner = parseExpression(repMatch[2], depth + 1);
      var innerTotalMs = inner.totalMs * count;
      var innerSummary = inner.steps.map(function (s) { return s.title; }).join(' -> ');
      return {
        kind: 'REPEAT',
        title: 'Repeat ' + count + '\u00d7 { ' + innerSummary + ' }',
        meta: count + ' iterations \u00b7 ' + innerTotalMs + ' ms',
        durationMs: innerTotalMs
      };
    }

    var waitMatch = RE_WAIT.exec(stepStr);
    if (waitMatch) {
      var rawVal = parseFloat(waitMatch[1]);
      var unit = (waitMatch[2] || 'ms').toLowerCase();
      var ms = (unit === 's' || unit === 'sec' || unit === 'seconds') ? Math.round(rawVal * 1000) : Math.round(rawVal);
      if (isNaN(ms) || ms < 1 || ms > 300000) {
        throw new Error('Wait duration must be between 1ms and 300,000ms.');
      }
      var jitter = waitMatch[3] ? parseInt(waitMatch[3], 10) : 0;
      var metaText = jitter > 0
        ? Math.max(0, ms - jitter) + '\u2013' + (ms + jitter) + ' ms'
        : ms + ' ms fixed';
      return {
        kind: 'WAIT',
        title: 'Wait ' + ms + 'ms' + (jitter > 0 ? ' \u00b1' + jitter + 'ms' : ''),
        meta: metaText,
        durationMs: ms
      };
    }

    var pressMatch = RE_PRESS.exec(stepStr);
    if (pressMatch) {
      var key = pressMatch[1];
      var holdMs = pressMatch[2] ? parseInt(pressMatch[2], 10) : 25;
      return {
        kind: 'KEY',
        title: 'Press [' + key + ']',
        meta: holdMs + 'ms hold',
        durationMs: holdMs
      };
    }

    var kdMatch = RE_KEYDOWN.exec(stepStr);
    if (kdMatch) {
      return {
        kind: 'KEYDOWN',
        title: 'KeyDown [' + kdMatch[1] + ']',
        meta: 'Hold state',
        durationMs: 10
      };
    }

    var kuMatch = RE_KEYUP.exec(stepStr);
    if (kuMatch) {
      return {
        kind: 'KEYUP',
        title: 'KeyUp [' + kuMatch[1] + ']',
        meta: 'Release state',
        durationMs: 10
      };
    }

    var clickMatch = RE_CLICK.exec(stepStr);
    if (clickMatch) {
      var kindRaw = (clickMatch[2] || 'click').toLowerCase();
      var btn = normalizeButtonLabel(clickMatch[1] || clickMatch[3] || kindRaw);
      var prefix = 'Click';
      if (kindRaw.indexOf('double') !== -1 || kindRaw === 'dclick') {
        prefix = 'DoubleClick';
      } else if (kindRaw.indexOf('down') !== -1) {
        prefix = 'MouseDown';
      } else if (kindRaw.indexOf('up') !== -1) {
        prefix = 'MouseUp';
      }
      var hasCoords = typeof clickMatch[4] === 'string' && typeof clickMatch[5] === 'string';
      var coordLabel = hasCoords ? 'at (' + clickMatch[4] + ', ' + clickMatch[5] + ')' : 'At cursor';
      return {
        kind: 'CLICK',
        title: btn + ' ' + prefix,
        meta: coordLabel,
        durationMs: prefix === 'DoubleClick' ? 50 : 20
      };
    }

    var moveMatch = RE_MOVE.exec(stepStr);
    if (moveMatch) {
      var rel = (moveMatch[1] && moveMatch[1].toLowerCase() !== 'to') || !!moveMatch[4];
      return {
        kind: 'MOVE',
        title: 'Move ' + (rel ? 'Relative ' : 'to ') + '(' + moveMatch[2] + ', ' + moveMatch[3] + ')',
        meta: rel ? 'Offset dX/dY' : 'Screen XY',
        durationMs: 5
      };
    }

    var scrollMatch = RE_SCROLL.exec(stepStr);
    if (scrollMatch) {
      var amt = 0;
      if (scrollMatch[3]) {
        amt = parseInt(scrollMatch[3], 10);
      } else {
        var dir = (scrollMatch[1] || 'up').toLowerCase();
        var mag = parseInt(scrollMatch[2], 10);
        amt = (dir === 'down' || dir === 'left') ? -mag : mag;
      }
      return {
        kind: 'SCROLL',
        title: 'Scroll ' + (amt >= 0 ? '+' + amt : String(amt)),
        meta: amt >= 0 ? 'Wheel Up' : 'Wheel Down',
        durationMs: 10
      };
    }

    throw new Error('Unrecognized DSL step: "' + stepStr + '". Try Press E, Wait 200ms \u00b110ms, Click, Move (500, 500), Scroll -3, or Repeat 3 { ... }.');
  }

  function parseExpression(expr, depth) {
    var tokens = splitTopLevelSteps(expr);
    if (!tokens.length) {
      throw new Error('Enter one or more steps separated by -> (for example: Press E -> Wait 200ms -> Click).');
    }
    var steps = [];
    var totalMs = 0;
    for (var i = 0; i < tokens.length; i++) {
      var step = parseSingleStep(tokens[i], depth);
      steps.push(step);
      totalMs += step.durationMs;
    }
    return { steps: steps, totalMs: totalMs };
  }

  function initDslPlayground() {
    var input = document.getElementById('dsl-input');
    var stepsEl = document.getElementById('dsl-steps');
    var errorEl = document.getElementById('dsl-error');
    var summaryEl = document.getElementById('dsl-summary');
    var cliTextEl = document.getElementById('dsl-cli-text');
    var runBtn = document.getElementById('dsl-run-btn');
    var copyCliBtn = document.getElementById('dsl-copy-cli');
    var templateBtns = document.querySelectorAll('.chip-btn[data-dsl]');
    if (!input || !stepsEl || !errorEl || !summaryEl || !cliTextEl || !runBtn || !copyCliBtn) {
      return;
    }

    var simTimer = null;
    var simRunning = false;
    var currentSteps = [];

    function stopSimulation() {
      if (simTimer) {
        window.clearTimeout(simTimer);
        simTimer = null;
      }
      simRunning = false;
      runBtn.innerHTML = '<svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><polygon points="6 4 20 12 6 20 6 4" /></svg><span>Simulate Dry-Run</span>';
      var cards = stepsEl.querySelectorAll('.step-card');
      for (var i = 0; i < cards.length; i++) {
        cards[i].classList.remove('is-running');
      }
    }

    function renderDsl() {
      stopSimulation();
      var expr = input.value;
      cliTextEl.textContent = 'ktap --expr "' + expr.replace(/"/g, '\\"') + '" --repeat 3 --dry-run';

      for (var t = 0; t < templateBtns.length; t++) {
        templateBtns[t].classList.toggle('is-active', templateBtns[t].getAttribute('data-dsl') === expr);
      }

      try {
        var parsed = parseExpression(expr, 0);
        currentSteps = parsed.steps;
        errorEl.hidden = true;
        errorEl.textContent = '';
        summaryEl.textContent = parsed.steps.length + (parsed.steps.length === 1 ? ' step' : ' steps') + ' \u00b7 ~' + parsed.totalMs + ' ms/cycle';

        stepsEl.textContent = '';
        for (var i = 0; i < parsed.steps.length; i++) {
          var s = parsed.steps[i];
          var colors = ACTION_PALETTE[s.kind] || ACTION_PALETTE.KEY;

          var card = document.createElement('div');
          card.className = 'step-card';
          card.style.setProperty('--step-stripe', colors.stripe);

          var main = document.createElement('div');
          main.className = 'step-main';

          var idx = document.createElement('span');
          idx.className = 'step-index';
          idx.textContent = '#' + (i + 1 < 10 ? '0' + (i + 1) : String(i + 1));

          var pill = document.createElement('span');
          pill.className = 'step-pill';
          pill.style.setProperty('--pill-bg', colors.bg);
          pill.style.setProperty('--pill-fg', colors.fg);
          pill.textContent = s.kind;

          var title = document.createElement('span');
          title.className = 'step-title';
          title.textContent = s.title;

          main.appendChild(idx);
          main.appendChild(pill);
          main.appendChild(title);

          var meta = document.createElement('span');
          meta.className = 'step-meta';
          meta.textContent = s.meta;

          card.appendChild(main);
          card.appendChild(meta);
          stepsEl.appendChild(card);
        }
        runBtn.disabled = false;
      } catch (err) {
        currentSteps = [];
        stepsEl.textContent = '';
        summaryEl.textContent = 'Invalid expression';
        errorEl.hidden = false;
        errorEl.textContent = err && err.message ? err.message : 'Unable to parse DSL expression.';
        runBtn.disabled = true;
      }
    }

    function runStepAt(index) {
      if (!simRunning) {
        return;
      }
      var cards = stepsEl.querySelectorAll('.step-card');
      if (!cards.length || index >= cards.length) {
        stopSimulation();
        return;
      }
      for (var i = 0; i < cards.length; i++) {
        cards[i].classList.toggle('is-running', i === index);
      }
      var stepDuration = currentSteps[index] ? Math.min(Math.max(currentSteps[index].durationMs * 2, 260), 900) : 350;
      simTimer = window.setTimeout(function () {
        runStepAt(index + 1);
      }, stepDuration);
    }

    runBtn.addEventListener('click', function () {
      if (simRunning) {
        stopSimulation();
        return;
      }
      if (!currentSteps.length) {
        return;
      }
      simRunning = true;
      runBtn.innerHTML = '<svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><rect x="6" y="6" width="12" height="12" /></svg><span>Stop Dry-Run</span>';
      runStepAt(0);
    });

    input.addEventListener('input', renderDsl);

    for (var i = 0; i < templateBtns.length; i++) {
      (function (btn) {
        btn.addEventListener('click', function () {
          input.value = btn.getAttribute('data-dsl') || '';
          renderDsl();
        });
      })(templateBtns[i]);
    }

    copyCliBtn.addEventListener('click', function () {
      copyTextWithFeedback(cliTextEl.textContent || '', copyCliBtn, 'Copy CLI');
    });

    renderDsl();
  }

  /* ------------------------------------------------------------------ *
   * 5. Clipboard Helpers
   * ------------------------------------------------------------------ */
  function copyTextWithFeedback(text, button, defaultLabel) {
    if (!text) {
      return;
    }
    var restore = function () {
      button.textContent = 'Copied';
      window.setTimeout(function () {
        button.textContent = defaultLabel;
      }, 1500);
    };

    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(restore).catch(function () {
        fallbackCopy(text);
        restore();
      });
    } else {
      fallbackCopy(text);
      restore();
    }
  }

  function fallbackCopy(text) {
    var area = document.createElement('textarea');
    area.value = text;
    area.setAttribute('readonly', '');
    area.style.position = 'fixed';
    area.style.left = '-9999px';
    document.body.appendChild(area);
    area.select();
    try {
      document.execCommand('copy');
    } catch (_err) {
      /* ignore */
    }
    document.body.removeChild(area);
  }

  function initCopyButtons() {
    var buttons = document.querySelectorAll('.copy-mini[data-copy]');
    for (var i = 0; i < buttons.length; i++) {
      (function (btn) {
        var defaultText = btn.textContent || 'Copy';
        btn.addEventListener('click', function () {
          copyTextWithFeedback(btn.getAttribute('data-copy') || '', btn, defaultText);
        });
      })(buttons[i]);
    }
  }

  /* ------------------------------------------------------------------ *
   * Init
   * ------------------------------------------------------------------ */
  applyHeroPlatform(CURRENT_VERSION);
  refreshLatestVersionFromGitHub();
  initMobileMenu();
  initWorkspaceTabs();
  initDslPlayground();
  initCopyButtons();
})();
