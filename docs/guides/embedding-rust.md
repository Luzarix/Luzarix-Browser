# A profile's page inside a Rust program

A program of yours can show the page of a running profile in its own window and pass the mouse and the keyboard to it.
The page needs no window of its own: its pictures come from the engine's compositor ([`frames.md`](../reference/frames.md)) and
input goes through the API ([`api.md`](../reference/api.md)), so the page sees a user. The library is
[`clients/rust`](../../clients/rust/README.md); Windows.

## Try it

```
cd service
cargo build --workspace
cargo run -p rust-view -- Shop --url https://example.com/
```

`rust-view` starts the profile `Shop` when it is not running (make one first: `lbctl profiles create Shop`), opens the
address and shows the page. `--ring` takes the pictures from shared memory, `--seconds N` closes the window by itself.
Its source is short: [`clients/examples/rust-view`](../../clients/examples/rust-view/src/app.rs).

## The four parts

1. **Frames.** Ask with `frames.open`, `kind: texture` for the GPU path or `ring` for shared memory, and open the ring
   of the answer's `name` with `frames::FrameReader`. The delivery ends with `frames.close` or with your connection.
2. **Drawing.** `screen::ScreenWindow::create(parent_hwnd, sink)` makes a child window inside yours, and a
   `screen::Presenter` draws into it from one render thread:
   - shared memory: `reader.read(&mut pixels)`, then `presenter.present(&pixels, width, height, stride)`;
   - textures: register as a texture consumer (`reader.register(true)`), open `frames::SharedTextures` with the
     ring's texture block, make the presenter with `Presenter::with_device(hwnd, textures.device())`, and per frame
     `reader.read_entry()`, `textures.queue_wait(fence_value)`,
     `presenter.present_texture(textures.texture(index))`, where `index` is the entry's `texture` minus 1.

   Fall back to shared memory when the ring has no texture block or the textures cannot be opened. A ring that reports
   `closed()` (the page changed size) is opened again under its name.
3. **Input.** The `sink` of the screen window reports `ScreenInput` events on the window's thread; pass them over a
   channel to `view::forward`, which turns each into `input.mouse`, `input.wheel` or `input.key`. Keep its
   `view::Geometry` current: `view` is the size of the screen window, and `show(&frame)` after each drawn frame.
4. **The cursor** is not part of the picture: on the event `page.cursor` call `screen::show_cursor(hwnd, &name)` on
   the window's thread.

A program without a window of its own can take `screen::HostWindow`, which holds one screen window, keeps the
picture's proportions and accepts orders from other threads. An application with its own window passes its handle to
`ScreenWindow::create` and places the screen window with `ScreenWindow::place`; call that, `show_cursor` and `destroy`
on the thread of your window, and stop drawing before `destroy`.
