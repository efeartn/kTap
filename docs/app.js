(function () {
  'use strict';

  var LATEST_DOWNLOAD_BASE = 'https://github.com/efeartn/kTap/releases/latest/download/';
  var navVersionEl = document.getElementById('nav-version');
  var CURRENT_VERSION = navVersionEl ? navVersionEl.textContent : 'v1.4.0';

  /* ------------------------------------------------------------------ *
   * 1. OS Auto-Detection & Hero CTA
   * ------------------------------------------------------------------ */
  function detectPlatformKey() {
    var ua = (navigator.userAgent || '').toLowerCase();
    var plat = (navigator.platform || '').toLowerCase();
    if (/android|iphone|ipad|ipod|mobile|cros/.test(ua) ||
        (plat === 'macintel' && navigator.maxTouchPoints > 1)) return null;
    if (ua.indexOf('mac') !== -1 || plat.indexOf('mac') !== -1) {
      return 'macos';
    }
    if (ua.indexOf('linux') !== -1 || plat.indexOf('linux') !== -1) {
      return 'linux';
    }
    return /windows|win32|win64/.test(ua + ' ' + plat) ? 'windows' : null;
  }

  function applyHeroPlatform(versionTag) {
    var btn = document.getElementById('hero-download-btn');
    var label = document.getElementById('hero-download-label');
    var meta = document.getElementById('hero-download-meta');
    if (!btn || !label || !meta) {
      return;
    }

    var os = detectPlatformKey();
    if (!os) {
      btn.href = '#download';
      label.textContent = 'Choose a download';
      meta.textContent = versionTag + ' · Free for desktop';
    } else if (os === 'macos') {
      btn.href = LATEST_DOWNLOAD_BASE + 'kTap-macOS-arm64';
      label.textContent = 'Download for macOS';
      meta.textContent = versionTag + ' · Apple Silicon';
    } else if (os === 'linux') {
      btn.href = LATEST_DOWNLOAD_BASE + 'kTap-Linux-x64';
      label.textContent = 'Download for Linux';
      meta.textContent = versionTag + ' · Linux x64';
    } else {
      btn.href = LATEST_DOWNLOAD_BASE + 'kTap-Setup-Windows-x64.exe';
      label.textContent = 'Download for Windows';
      meta.textContent = versionTag + ' · Free x64 installer';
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

    function closeMenu() {
      toggle.setAttribute('aria-expanded', 'false');
      menu.hidden = true;
    }
    document.addEventListener('keydown', function (event) {
      if (event.key === 'Escape' && !menu.hidden) {
        closeMenu();
        toggle.focus();
      }
    });
    document.addEventListener('click', function (event) {
      if (!menu.contains(event.target) && !toggle.contains(event.target)) closeMenu();
    });
    window.matchMedia('(max-width: 980px)').addEventListener('change', closeMenu);
    var links = menu.querySelectorAll('a');
    for (var i = 0; i < links.length; i++) {
      links[i].addEventListener('click', closeMenu);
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
      caption: 'Double-click a step to edit it. Use the Loop panel to adjust playback speed, repeat settings, and hotkeys.',
      isHud: false
    },
    simple: {
      src: 'screenshots/simple_mode.png',
      width: 1400,
      height: 950,
      alt: 'kTap Simple Mode showing Key Repeater speed presets and Active Sequence Preview',
      caption: 'Bind a key, choose an interval and adjust playback speed. Simple mode shows the expected cycle time and the actual variance in milliseconds.',
      isHud: false
    },
    inspector: {
      src: 'screenshots/step_inspector.png',
      width: 1200,
      height: 800,
      alt: 'kTap Step Inspector modal editor with Bind Key and 3-second Pick XY capture',
      caption: 'Double-click any step or press Enter to edit key holds, wait jitter, mouse coordinates with a 3-second Pick XY countdown, or nested repeat blocks.',
      isHud: false
    },
    hud: {
      src: 'screenshots/mini_hud.png',
      width: 550,
      height: 88,
      alt: 'kTap always-on-top compact floating Mini-HUD pill showing Ready status, Start, Panic, and Expand buttons',
      caption: 'Mini HUD collapses kTap into a lightweight floating pill over games or desktop apps with live status badges, cycle counters, F6 Start/Stop, and F12 Panic.',
      isHud: true
    },
    updater: {
      src: 'screenshots/updater_modal.png',
      width: 1200,
      height: 775,
      alt: 'kTap verified in-app GitHub Releases updater dialog',
      caption: 'Built-in updater checks GitHub Releases on launch, previews release notes, and verifies binary SHA-256 checksums before swapping files cleanly.',
      isHud: false
    }
  };

  function initWorkspaceTabs() {
    var tabs = document.querySelectorAll('.tab-btn[data-view]');
    var stage = document.getElementById('workspace-stage');
    var img = document.getElementById('workspace-img');
    var caption = document.getElementById('workspace-caption-text');
    if (!tabs.length || !stage || !img || !caption) {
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
        tabs[i].id = 'view-' + tabs[i].dataset.view;
        tabs[i].setAttribute('aria-controls', stage.id);
        tabs[i].tabIndex = active ? 0 : -1;
        tabs[i].classList.toggle('is-active', active);
        tabs[i].setAttribute('aria-selected', active ? 'true' : 'false');
      }

      stage.classList.toggle('is-hud', view.isHud);
      img.src = view.src;
      img.width = view.width;
      img.height = view.height;
      img.alt = view.alt;
      stage.setAttribute('aria-labelledby', btn.id);
      caption.textContent = view.caption;
    }

    selectTab(tabs[0]);
    var viewer = document.getElementById('viewer');
    document.getElementById('expand-view').addEventListener('click', function () {
      var large = viewer.querySelector('img');
      large.src = img.src;
      large.alt = img.alt;
      large.style.width = stage.classList.contains('is-hud') ? 'min(550px, 90vw)' : '';
      viewer.showModal();
    });
    viewer.addEventListener('click', function (event) {
      if (event.target === viewer) viewer.close();
    });
    for (var i = 0; i < tabs.length; i++) {
      (function (index) {
        tabs[index].addEventListener('click', function () {
          selectTab(tabs[index]);
        });
        tabs[index].addEventListener('keydown', function (ev) {
          if (ev.key === 'Home' || ev.key === 'End') {
            ev.preventDefault();
            var edge = tabs[ev.key === 'Home' ? 0 : tabs.length - 1];
            edge.focus();
            selectTab(edge);
          } else if (ev.key === 'ArrowRight') {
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
    REPEAT: { bg: '#2C1625', fg: '#F472B6', stripe: '#F472B6' },
    TYPE: { bg: '#11262B', fg: '#22D3EE', stripe: '#22D3EE' }
  };

  function initDslPlayground() {
    var input = document.getElementById('dsl-input');
    var stepsEl = document.getElementById('dsl-steps');
    var errorEl = document.getElementById('dsl-error');
    var summaryEl = document.getElementById('dsl-summary');
    var cliTextEl = document.getElementById('dsl-cli-text');
    var runBtn = document.getElementById('dsl-run-btn');
    var copyCliBtn = document.getElementById('dsl-copy-cli');
    var shareBtn = document.getElementById('dsl-share-link');
    var speed = document.getElementById('dsl-speed');
    var rate = document.getElementById('dsl-rate');
    var templateBtns = document.querySelectorAll('.chip-btn[data-dsl]');
    if (!input || !stepsEl || !errorEl || !summaryEl || !cliTextEl || !runBtn || !copyCliBtn) {
      return;
    }

    // Hydrate shareable ?dsl=...&speed=... query parameters on load
    if (window.URLSearchParams) {
      var params = new URLSearchParams(window.location.search);
      var sharedDsl = params.get('dsl');
      var sharedSpeed = parseFloat(params.get('speed') || '');
      if (sharedDsl && sharedDsl.length <= 4096) {
        input.value = sharedDsl;
      }
      if (!isNaN(sharedSpeed) && sharedSpeed >= 0.25 && sharedSpeed <= 4.0) {
        speed.value = String(Math.round(sharedSpeed * 20) / 20);
      }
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
      runBtn.innerHTML = '<svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><polygon points="6 4 20 12 6 20 6 4" /></svg><span>Preview steps</span>';
      var cards = stepsEl.querySelectorAll('.step-card');
      for (var i = 0; i < cards.length; i++) {
        cards[i].classList.remove('is-running');
      }
    }

    function renderDsl() {
      stopSimulation();
      var expr = input.value;
      var multiplier = Number(speed.value);
      rate.textContent = multiplier.toFixed(2) + '×';
      speed.setAttribute('aria-valuetext', rate.textContent);
      cliTextEl.textContent = '';
      copyCliBtn.disabled = true;

      for (var t = 0; t < templateBtns.length; t++) {
        templateBtns[t].classList.toggle('is-active', templateBtns[t].getAttribute('data-dsl') === expr);
      }

      try {
        var parsed = window.parseKTapExpression(expr);
        currentSteps = parsed.steps;
        input.setAttribute('aria-invalid', 'false');
        if (!/["$\\`]/.test(expr)) {
          cliTextEl.textContent = 'ktap --expr "' + expr + '" --repeat 3' +
            (multiplier === 1 ? '' : ' --speed ' + multiplier) + ' --dry-run';
          copyCliBtn.disabled = false;
        } else if (!/[']/.test(expr)) {
          cliTextEl.textContent = "ktap --expr '" + expr + "' --repeat 3" +
            (multiplier === 1 ? '' : ' --speed ' + multiplier) + ' --dry-run';
          copyCliBtn.disabled = false;
        } else {
          cliTextEl.textContent = 'Use named keys such as Grave and Backslash to copy a command.';
        }
        errorEl.hidden = true;
        errorEl.textContent = '';
        summaryEl.textContent = parsed.steps.length + (parsed.steps.length === 1 ? ' step' : ' steps') + ' \u00b7 ~' + Math.round(parsed.totalMs / multiplier) + ' ms';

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
        input.setAttribute('aria-invalid', 'true');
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
      var stepDuration = currentSteps[index] ? Math.min(Math.max((currentSteps[index].durationMs + 160) * 2 / Number(speed.value), 150), 1800) : 350;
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
      runBtn.innerHTML = '<svg width="12" height="12" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><rect x="6" y="6" width="12" height="12" /></svg><span>Stop preview</span>';
      runStepAt(0);
    });

    input.addEventListener('input', renderDsl);
    speed.addEventListener('input', renderDsl);
    document.getElementById('dsl-reset').addEventListener('click', function () {
      speed.value = '1';
      renderDsl();
    });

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

    if (shareBtn) {
      shareBtn.addEventListener('click', function () {
        var multiplier = Number(speed.value);
        var q = '?dsl=' + encodeURIComponent(input.value);
        if (multiplier !== 1) {
          q += '&speed=' + encodeURIComponent(String(multiplier));
        }
        var shareUrl = window.location.origin + window.location.pathname + q + '#dsl';
        copyTextWithFeedback(shareUrl, shareBtn, 'Share Link');
      });
    }

    renderDsl();
  }

  /* ------------------------------------------------------------------ *
   * 5. Clipboard Helpers
   * ------------------------------------------------------------------ */
  function copyTextWithFeedback(text, button, defaultLabel) {
    if (!text) {
      return;
    }
    var restore = function (success) {
      button.textContent = success === false ? 'Copy failed' : 'Copied';
      window.setTimeout(function () {
        button.textContent = defaultLabel;
      }, 1500);
    };

    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(restore).catch(function () {
        restore(fallbackCopy(text));
      });
    } else {
      restore(fallbackCopy(text));
    }
  }

  function fallbackCopy(text) {
    var buttonFocus = document.activeElement;
    var area = document.createElement('textarea');
    area.value = text;
    area.setAttribute('readonly', '');
    area.style.position = 'fixed';
    area.style.left = '-9999px';
    document.body.appendChild(area);
    area.select();
    try {
      return document.execCommand('copy');
    } catch (_err) {
      return false;
    } finally {
      document.body.removeChild(area);
      buttonFocus?.focus();
    }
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
  function initDemo() {
    var play = document.getElementById('demo-play');
    var stage = document.querySelector('.key-stage');
    var labels = document.querySelectorAll('.demo-track .demo-step');
    var status = document.getElementById('demo-state');
    if (!play || !stage || !status || !labels.length) {
      return;
    }
    var reduceMotion = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    var chords = [['Ctrl', 'C'], ['Alt', 'Tab'], ['Ctrl', 'V']];
    var timer = null;
    function show(index) {
      labels.forEach(function (label, i) {
        label.classList.toggle('current', i === index);
        label.setAttribute('aria-pressed', i === index ? 'true' : 'false');
      });
      document.getElementById('key-mod').textContent = chords[index][0];
      document.getElementById('key-main').textContent = chords[index][1];
    }
    function reset() {
      clearTimeout(timer);
      timer = null;
      stage.classList.remove('pressed');
      play.textContent = '\u25b6  Play preview';
      status.textContent = 'Ctrl+C \u2192 Alt+Tab \u2192 Ctrl+V';
      show(0);
    }
    function advance(index) {
      if (index === chords.length) return reset();
      show(index);
      status.textContent = (index + 1) + ' / 3 \u00b7 ' + labels[index].textContent;
      if (!reduceMotion) {
        stage.classList.add('pressed');
      }
      timer = setTimeout(function () {
        stage.classList.remove('pressed');
        timer = setTimeout(function () { advance(index + 1); }, reduceMotion ? 260 : 390);
      }, reduceMotion ? 320 : 610);
    }
    labels.forEach(function (label, index) {
      label.addEventListener('click', function () {
        clearTimeout(timer);
        timer = null;
        play.textContent = '\u25b6  Play preview';
        show(index);
        status.textContent = (index + 1) + ' / 3 \u00b7 ' + label.textContent + ' (' + chords[index][0] + '+' + chords[index][1] + ')';
        if (!reduceMotion) {
          stage.classList.add('pressed');
          setTimeout(function () { stage.classList.remove('pressed'); }, 180);
        }
      });
    });
    play.addEventListener('click', function () {
      if (timer) return reset();
      play.textContent = '\u25a0  Stop preview';
      advance(0);
    });
  }

  initDemo();
  applyHeroPlatform(CURRENT_VERSION);
  refreshLatestVersionFromGitHub();
  initMobileMenu();
  initWorkspaceTabs();
  initDslPlayground();
  initCopyButtons();
})();
