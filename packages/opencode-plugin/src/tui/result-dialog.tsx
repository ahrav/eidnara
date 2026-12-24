/** @jsxImportSource @opentui/solid */

import type { TuiPluginApi } from "@opencode-ai/plugin/tui";
import { useKeyboard, useTerminalDimensions } from "@opentui/solid";

/** The rows a dialog takes below its top edge beside its text: the title, the closing line and the space around them. */
const FRAME_ROWS = 7;
const MIN_TEXT_ROWS = 3;

/**
 * Shows the answer to a command. OpenCode's own alert cuts a text that is longer than the terminal,
 * so this one scrolls by the arrow keys, while its title and its closing line stay. OpenCode binds the
 * page, home and end keys to the session behind a dialog, and they close it. OpenCode places a dialog a
 * quarter down the terminal and closes it on escape.
 * Beside a scroll bar OpenTUI wraps text one column wider than it shows, so one column stays free.
 */
export const ResultDialog = (props: { api: TuiPluginApi; title: string; message: string }) => {
    const theme = () => props.api.theme.current;
    const terminal = useTerminalDimensions();
    const textRows = () => {
        const { height } = terminal();
        return Math.max(MIN_TEXT_ROWS, height - Math.floor(height / 4) - FRAME_ROWS);
    };
    useKeyboard((key) => {
        if (key.name === "return") props.api.ui.dialog.clear();
    });
    // A drag that ends on the closing line copies text and closes nothing.
    const closeByClick = () => {
        if (!props.api.renderer.getSelection()?.getSelectedText()) props.api.ui.dialog.clear();
    };
    return (
        <box flexDirection="column" paddingLeft={2} paddingRight={2} paddingBottom={1} gap={1}>
            <text fg={theme().text} flexShrink={0}>
                <b>{props.title}</b>
            </text>
            <scrollbox focused maxHeight={textRows()} paddingRight={1}>
                <text fg={theme().textMuted}>{props.message}</text>
            </scrollbox>
            {/* biome-ignore lint/a11y/noStaticElementInteractions: opentui `text` is a terminal layout node, not a DOM element. */}
            <text fg={theme().textMuted} flexShrink={0} onMouseUp={closeByClick}>
                ↑/↓ scroll · enter or esc close
            </text>
        </box>
    );
};
