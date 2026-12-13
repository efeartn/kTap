// Browser preview of src/models/dsl.rs. Keep the same input limits and nominal timing.
(function () {
  'use strict';

  // Canonical key names and aliases from src/models/keymap.rs.
  var keyNames = new Map();
  [
    'Ctrl control lctrl leftctrl', 'RCtrl rightctrl rightcontrol', 'Shift lshift leftshift',
    'RShift rightshift', 'Alt lalt leftalt menu option opt', 'RAlt rightalt altgr roption ropt',
    'Win lwin windows super meta cmd command', 'RWin rightwin rcmd rcommand',
    'Backspace bksp bs', 'Tab', 'Enter return ret', 'Pause break', 'CapsLock caps', 'Esc escape',
    'Space spacebar spc', 'PageUp pgup prior', 'PageDown pgdn next', 'End', 'Home',
    'Left leftarrow arrowleft', 'Up uparrow arrowup', 'Right rightarrow arrowright',
    'Down downarrow arrowdown', 'PrintScreen prtsc sysrq snapshot', 'Insert ins', 'Delete del',
    'NumLock', 'ScrollLock scrlk', 'NumpadMultiply nummultiply multiply', 'NumpadAdd numadd add',
    'NumpadSubtract numsubtract subtract', 'NumpadDecimal numdecimal decimal',
    'NumpadDivide numdivide divide', 'Semicolon ; oem1', 'Equals equal = plus', 'Comma ,',
    'Minus - hyphen underscore', 'Period . dot', 'Slash / forwardslash', 'Grave ` tilde ~ backtick',
    'LeftBracket [ lbracket', 'Backslash \\', 'RightBracket ] rbracket', "Quote ' apostrophe"
  ].forEach(function (group) {
    var names = group.split(' ');
    names.forEach(function (key) { keyNames.set(key.toLowerCase(), names[0]); });
  });

  function normalizeKey(raw) {
    var key = raw.trim().toLowerCase();
    if (/^d?[0-9]$/.test(key)) return key.slice(-1);
    if (/^(np|num|numpad)[0-9]$/.test(key)) return 'Numpad' + key.slice(-1);
    if (/^([a-z]|f([1-9]|1[0-9]|2[0-4]))$/.test(key)) return key.toUpperCase();
    if (!keyNames.has(key)) throw new Error('Unknown key “' + key + '”. Try E, Enter, or Ctrl+C.');
    return keyNames.get(key);
  }

  function keyCombo(raw, step) {
    if (/\s\[/.test(step) && raw.length > 1 && raw.endsWith(']')) raw = raw.slice(0, -1);
    var keys = raw.split('+').map(normalizeKey);
    if (keys.length > 4 || new Set(keys).size !== keys.length) {
      throw new Error('Use up to four different keys in a shortcut.');
    }
    return keys.join('+');
  }

  function checkCoordinates(x, y) {
    if ([x, y].some(function (value) { return value < -32768 || value > 32767; })) {
      throw new Error('Coordinates must be between -32768 and 32767.');
    }
  }

  var RE_WAIT = /^(?:wait|sleep|delay|pause)?\s*(\d+(?:\.\d+)?)\s*(ms|s|sec|seconds|milliseconds)?(?:\s*(?:\+-|\u00b1|~)\s*(\d+)\s*(?:ms)?)?$/i;
  var RE_PRESS = /^(?:press|tap|key|send)\s+\[?([A-Za-z0-9_+;\-=,./`\[\]\\']+)\]?(?:\s*\(\s*hold\s+(\d+)\s*ms\s*\))?$/i;
  var RE_KEYDOWN = /^(?:keydown|hold(?:\s+key(?:\s+down)?)?)\s+\[?([A-Za-z0-9_;\-=,./`\[\]\\']+)\]?$/i;
  var RE_KEYUP = /^(?:keyup|release(?:\s+key(?:\s+up)?)?)\s+\[?([A-Za-z0-9_;\-=,./`\[\]\\']+)\]?$/i;
  var RE_CLICK = /^(?:(left|right|middle|x1|x2|l|r|m)?\s*(double[\s\-]?click|dclick|click|lclick|rclick|mclick|mousedown|mouseup|button\s+down|button\s+up))(?:\s+(left|right|middle|x1|x2))?(?:\s+at\s+(?:cursor|\(\s*(-?\d+)\s*,\s*(-?\d+)\s*\)))?(?:\s*\(\s*hold\s+(\d+)\s*ms\s*\))?$/i;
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
    if (waitMatch && (waitMatch[2] || /^(wait|sleep|delay|pause)/i.test(stepStr))) {
      var rawVal = parseFloat(waitMatch[1]);
      var unit = (waitMatch[2] || 'ms').toLowerCase();
      var ms = (unit === 's' || unit === 'sec' || unit === 'seconds') ? Math.round(rawVal * 1000) : Math.round(rawVal);
      ms = Math.max(1, ms);
      if (ms > 3600000) {
        throw new Error('Wait duration must be between 1ms and 3,600,000ms.');
      }
      var jitter = waitMatch[3] ? parseInt(waitMatch[3], 10) : 0;
      if (jitter > 600000) throw new Error('Wait jitter cannot exceed 600,000ms.');
      var metaText = jitter > 0
        ? Math.max(1, ms - jitter) + '\u2013' + (ms + jitter) + ' ms'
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
      var key = keyCombo(pressMatch[1], stepStr);
      var holdMs = pressMatch[2] ? parseInt(pressMatch[2], 10) : 25;
      if (holdMs > 60000) throw new Error('Key holds cannot exceed 60,000ms.');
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
        title: 'KeyDown [' + keyCombo(kdMatch[1], stepStr) + ']',
        meta: 'Hold state',
        durationMs: 0
      };
    }

    var kuMatch = RE_KEYUP.exec(stepStr);
    if (kuMatch) {
      return {
        kind: 'KEYUP',
        title: 'KeyUp [' + keyCombo(kuMatch[1], stepStr) + ']',
        meta: 'Release state',
        durationMs: 0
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
      if (hasCoords) checkCoordinates(clickMatch[4], clickMatch[5]);
      var clickHold = clickMatch[6] ? Number(clickMatch[6]) : 25;
      if (clickHold > 60000) throw new Error('Click holds cannot exceed 60,000ms.');
      var coordLabel = hasCoords ? 'at (' + clickMatch[4] + ', ' + clickMatch[5] + ')' : 'At cursor';
      return {
        kind: 'CLICK',
        title: btn + ' ' + prefix,
        meta: coordLabel + (clickMatch[6] ? ' · ' + clickHold + 'ms hold' : ''),
        durationMs: prefix === 'DoubleClick' ? 2 * clickHold + 40 : prefix === 'Click' ? clickHold : 0
      };
    }

    var moveMatch = RE_MOVE.exec(stepStr);
    if (moveMatch) {
      checkCoordinates(moveMatch[2], moveMatch[3]);
      var rel = (moveMatch[1] && moveMatch[1].toLowerCase() !== 'to') || !!moveMatch[4];
      return {
        kind: 'MOVE',
        title: 'Move ' + (rel ? 'Relative ' : 'to ') + '(' + moveMatch[2] + ', ' + moveMatch[3] + ')',
        meta: rel ? 'Offset dX/dY' : 'Screen XY',
        durationMs: 0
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
      if (!amt || Math.abs(amt) > 1000) throw new Error('Scroll by 1 to 1,000 ticks.');
      var direction = dir || (amt > 0 ? 'up' : 'down');
      return {
        kind: 'SCROLL',
        title: 'Scroll ' + direction + ' ' + Math.abs(amt),
        meta: (dir === 'left' || dir === 'right') ? 'Horizontal' : 'Vertical',
        durationMs: 0
      };
    }

    return { kind: 'KEY', title: 'Press [' + keyCombo(stepStr, '') + ']', meta: '25ms hold', durationMs: 25 };
  }

  function parseExpression(expr, depth = 0) {
    if (expr.length > 4096) throw new Error('The browser preview supports up to 4,096 characters.');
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
      if (!Number.isSafeInteger(totalMs)) throw new Error('Sequence is too long to preview.');
    }
    return { steps: steps, totalMs: totalMs };
  }

  if (typeof module !== 'undefined') module.exports = parseExpression;
  else window.parseKTapExpression = parseExpression;
})();
