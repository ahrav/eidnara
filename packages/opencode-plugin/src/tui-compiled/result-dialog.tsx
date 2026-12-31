import { createComponent as _$createComponent } from "opentui:runtime-module:%40opentui%2Fsolid";
import { effect as _$effect } from "opentui:runtime-module:%40opentui%2Fsolid";
import { createTextNode as _$createTextNode } from "opentui:runtime-module:%40opentui%2Fsolid";
import { insertNode as _$insertNode } from "opentui:runtime-module:%40opentui%2Fsolid";
import { insert as _$insert } from "opentui:runtime-module:%40opentui%2Fsolid";
import { setProp as _$setProp } from "opentui:runtime-module:%40opentui%2Fsolid";
import { createElement as _$createElement } from "opentui:runtime-module:%40opentui%2Fsolid";
/** @jsxImportSource @opentui/solid */

import { useKeyboard, useTerminalDimensions } from "opentui:runtime-module:%40opentui%2Fsolid";
/** The rows a dialog takes below its top edge beside its text: the title, the closing line and the space around them. */
const FRAME_ROWS = 7;
const MIN_TEXT_ROWS = 3;

/**
 * A dialog whose content scrolls. OpenCode cuts a dialog that is longer than the terminal, its own
 * alert among them, so this one scrolls by the arrow keys, while its title and its closing line stay.
 * OpenCode binds the page, home and end keys to the session behind a dialog, and they close it. OpenCode
 * places a dialog a quarter down the terminal and closes it on escape.
 * Beside a scroll bar OpenTUI wraps text one column wider than it shows, so one column stays free.
 */
export const ScrollingDialog = props => {
  const theme = () => props.api.theme.current;
  const terminal = useTerminalDimensions();
  const textRows = () => {
    const {
      height
    } = terminal();
    return Math.max(MIN_TEXT_ROWS, height - Math.floor(height / 4) - FRAME_ROWS);
  };
  useKeyboard(key => {
    if (key.name === "return") props.api.ui.dialog.clear();
  });
  // A drag that ends on the closing line copies text and closes nothing.
  const closeByClick = () => {
    if (!props.api.renderer.getSelection()?.getSelectedText()) props.api.ui.dialog.clear();
  };
  return (() => {
    var _el$ = _$createElement("box"),
      _el$2 = _$createElement("text"),
      _el$3 = _$createElement("b"),
      _el$4 = _$createElement("scrollbox"),
      _el$5 = _$createElement("text");
    _$insertNode(_el$, _el$2);
    _$insertNode(_el$, _el$4);
    _$insertNode(_el$, _el$5);
    _$setProp(_el$, "flexDirection", "column");
    _$setProp(_el$, "paddingLeft", 2);
    _$setProp(_el$, "paddingRight", 2);
    _$setProp(_el$, "paddingBottom", 1);
    _$setProp(_el$, "gap", 1);
    _$insertNode(_el$2, _el$3);
    _$setProp(_el$2, "flexShrink", 0);
    _$insert(_el$3, () => props.title);
    _$setProp(_el$4, "focused", true);
    _$setProp(_el$4, "paddingRight", 1);
    _$insert(_el$4, () => props.children);
    _$insertNode(_el$5, _$createTextNode(`↑/↓ scroll · enter or esc close`));
    _$setProp(_el$5, "flexShrink", 0);
    _$setProp(_el$5, "onMouseUp", closeByClick);
    _$effect(_p$ => {
      var _v$ = theme().text,
        _v$2 = textRows(),
        _v$3 = theme().textMuted;
      _v$ !== _p$.e && (_p$.e = _$setProp(_el$2, "fg", _v$, _p$.e));
      _v$2 !== _p$.t && (_p$.t = _$setProp(_el$4, "maxHeight", _v$2, _p$.t));
      _v$3 !== _p$.a && (_p$.a = _$setProp(_el$5, "fg", _v$3, _p$.a));
      return _p$;
    }, {
      e: undefined,
      t: undefined,
      a: undefined
    });
    return _el$;
  })();
};

/** Stands while a command waits. It binds no key: Enter, pressed once too often behind the command, must not end the wait. */
export const WaitDialog = props => (() => {
  var _el$7 = _$createElement("box"),
    _el$8 = _$createElement("text"),
    _el$9 = _$createElement("b"),
    _el$0 = _$createElement("text");
  _$insertNode(_el$7, _el$8);
  _$insertNode(_el$7, _el$0);
  _$setProp(_el$7, "flexDirection", "column");
  _$setProp(_el$7, "paddingLeft", 2);
  _$setProp(_el$7, "paddingRight", 2);
  _$setProp(_el$7, "paddingBottom", 1);
  _$setProp(_el$7, "gap", 1);
  _$insertNode(_el$8, _el$9);
  _$insert(_el$9, () => props.title);
  _$insert(_el$0, () => props.message);
  _$effect(_p$ => {
    var _v$4 = props.api.theme.current.text,
      _v$5 = props.api.theme.current.textMuted;
    _v$4 !== _p$.e && (_p$.e = _$setProp(_el$8, "fg", _v$4, _p$.e));
    _v$5 !== _p$.t && (_p$.t = _$setProp(_el$0, "fg", _v$5, _p$.t));
    return _p$;
  }, {
    e: undefined,
    t: undefined
  });
  return _el$7;
})();

/** Shows the answer to a command. */
export const ResultDialog = props => _$createComponent(ScrollingDialog, {
  get api() {
    return props.api;
  },
  get title() {
    return props.title;
  },
  get children() {
    var _el$1 = _$createElement("text");
    _$insert(_el$1, () => props.message);
    _$effect(_$p => _$setProp(_el$1, "fg", props.api.theme.current.textMuted, _$p));
    return _el$1;
  }
});