import Clutter from 'gi://Clutter';
import Cogl from 'gi://Cogl';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import St from 'gi://St';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';

const F = Gio.SubprocessFlags;
const encoder = new TextEncoder();

export default class Pawly extends Extension {
    enable() {
        this._exe = '/usr/bin/pawly';
        this._button = new PanelMenu.Button(0, 'Pawly');
        this._button.add_child(new St.Icon({
            gicon: Gio.icon_new_for_string(GLib.build_filenamev([this.path, 'pawly.png'])),
            style_class: 'system-status-icon',
        }));
        Main.panel.addToStatusArea(this.uuid, this._button);
        const zh = GLib.get_language_names()[0].startsWith('zh');
        this._button.menu.addAction(zh ? '打开设置' : 'Settings', () => {
            if (!this._worker)
                this._start();
            Gio.Subprocess.new([this._exe, '--settings'], F.NONE);
        });
        this._button.menu.addAction(zh ? '投放或收起毛线球' : 'Toggle yarn', () => {
            if (!this._worker)
                this._start();
            this._toggle = true;
        });
        this._button.menu.addAction(zh ? '启动或暂停 Pawly' : 'Start or pause Pawly',
            () => this._worker ? this._stop() : this._start());
        this._start();
    }

    _start() {
        const worker = Gio.Subprocess.new([this._exe, '--gnome-worker'], F.STDIN_PIPE | F.STDOUT_PIPE);
        this._worker = worker;
        this._cancel = new Gio.Cancellable();
        this._ball = new Clutter.Actor({visible: false, reactive: true});
        this._cat = new Clutter.Actor({visible: false});
        for (const actor of [this._ball, this._cat])
            Main.layoutManager.addChrome(actor, {trackFullscreen: true});
        this._toggle = false;
        this._scroll = this._clicks = this._buttons = 0;
        this._idle = 0;
        this._events = global.stage.connect('captured-event', (_stage, event) => {
            if (Main.overview.visible || Main.sessionMode.isLocked)
                return Clutter.EVENT_PROPAGATE;
            if (event.type() === Clutter.EventType.SCROLL) {
                const direction = event.get_scroll_direction();
                if (direction === Clutter.ScrollDirection.SMOOTH)
                    this._scroll -= 6 * event.get_scroll_delta()[1];
                else if (direction === Clutter.ScrollDirection.UP)
                    this._scroll += 6;
                else if (direction === Clutter.ScrollDirection.DOWN)
                    this._scroll -= 6;
            } else if (event.type() === Clutter.EventType.BUTTON_PRESS) {
                this._clicks |= [0, 1, 4, 2][event.get_button()] ?? 0;
            }
            return Clutter.EVENT_PROPAGATE;
        });
        this._busy = false;
        this._timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 33, () => {
            if (Main.overview.visible || Main.sessionMode.isLocked) {
                this._cat.hide();
                this._ball.hide();
                this._clicks = this._scroll = 0;
            } else if (!this._busy) {
                this._sample(worker);
            }
            return GLib.SOURCE_CONTINUE;
        });
    }

    // One request at a time. Never block Shell or queue frames behind a slow GPU.
    async _sample(worker) {
        this._busy = true;
        const cancel = this._cancel;
        try {
            const [x, y, mask] = global.get_pointer();
            const buttons = ((mask >> 8) & 1) | ((mask >> 9) & 2) | ((mask >> 7) & 4);
            const clicks = this._clicks | (buttons & ~this._buttons);
            const m = Main.layoutManager.monitors.find(r => x >= r.x && y >= r.y &&
                x < r.x + r.width && y < r.y + r.height) ?? Main.layoutManager.primaryMonitor;
            if (!m)
                return;
            const area = Main.layoutManager.getWorkAreaForMonitor(m.index);
            const idle = global.backend.get_core_idle_monitor().get_idletime();
            const typed = idle < this._idle && x === this._x && y === this._y &&
                !clicks && !this._scroll && buttons === this._buttons;
            const input = [x, y, buttons, clicks, this._scroll, area.x, area.y, area.width,
                area.height, Number(typed), Number(this._toggle)];
            this._idle = idle;
            this._x = x;
            this._y = y;
            this._buttons = buttons;
            this._toggle = false;
            this._clicks = this._scroll = 0;
            await io(worker.get_stdin_pipe(), 'write_all', encoder.encode(input.join(' ') + '\n'),
                GLib.PRIORITY_DEFAULT, cancel);
            const stream = worker.get_stdout_pipe();
            const header = await readExactly(stream, 36, cancel);
            if (!header)
                return this._worker === worker && this._stop();
            const view = new DataView(header.buffer);
            const [cx, cy, w, h, grab, bx, by, bw, bh] =
                Array.from({length: 9}, (_, i) => view.getInt32(i * 4, true));
            if ([w, h, bw, bh].some(v => v < 0 || v > 512))
                throw new Error('Invalid Pawly frame size');
            const bytes = await readExactly(stream, 4 * (w * h + bw * bh), cancel);
            if (worker !== this._worker || !bytes || Main.overview.visible || Main.sessionMode.isLocked)
                return;
            this._cat.reactive = Boolean(grab);
            this._paint(this._ball, bx, by, bw, bh, bytes.subarray(w * h * 4));
            this._paint(this._cat, cx, cy, w, h, bytes.subarray(0, w * h * 4));
        } catch (error) {
            if (worker === this._worker) {
                console.error('Pawly', error);
                this._stop();
            }
        } finally {
            if (worker === this._worker)
                this._busy = false;
        }
    }

    _paint(actor, x, y, w, h, data) {
        if (!w || !h) {
            actor.hide();
            return;
        }
        const image = St.ImageContent.new_with_preferred_size(w, h);
        const cogl = global.stage.get_context().get_backend().get_cogl_context();
        image.set_bytes(cogl, new GLib.Bytes(data), Cogl.PixelFormat.RGBA_8888_PRE, w, h, w * 4);
        actor.set_content(image);
        actor.set_position(x, y);
        actor.set_size(w, h);
        actor.show();
    }

    _stop() {
        if (!this._worker)
            return;
        GLib.Source.remove(this._timer);
        global.stage.disconnect(this._events);
        const worker = this._worker;
        this._worker = null;
        this._cancel.cancel();
        // A pending async write cannot be closed synchronously. Terminating
        // only our read-only renderer also wakes any blocked pipe readers.
        worker.force_exit();
        for (const actor of [this._cat, this._ball]) {
            Main.layoutManager.removeChrome(actor);
            actor.destroy();
        }
        this._cat = this._ball = this._cancel = null;
    }

    disable() {
        this._stop();
        this._button.destroy();
        this._button = null;
    }
}

// Use local wrappers instead of modifying shared GJS prototypes.
function io(stream, method, ...args) {
    return new Promise((resolve, reject) => {
        stream[method + '_async'](...args, (source, res) => {
            try {
                resolve(source[method + '_finish'](res));
            } catch (error) {
                reject(error);
            }
        });
    });
}

async function readExactly(stream, count, cancel) {
    const result = new Uint8Array(count);
    let offset = 0;
    while (offset < count) {
        const block = await io(stream, 'read_bytes', count - offset, GLib.PRIORITY_DEFAULT, cancel);
        if (!block.get_size())
            return null;
        result.set(block.get_data(), offset);
        offset += block.get_size();
    }
    return result;
}
