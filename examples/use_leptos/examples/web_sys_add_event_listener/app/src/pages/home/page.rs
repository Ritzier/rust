use leptos::{html::Div, prelude::*};

use leptos_router::{LazyRoute, lazy_route};

#[cfg(feature = "hydrate")]
use leptos::html::ElementType;

#[cfg(feature = "hydrate")]
use send_wrapper::SendWrapper;

#[cfg(feature = "hydrate")]
use web_sys::{
    DomRect, MouseEvent,
    wasm_bindgen::{JsCast, prelude::Closure},
};

pub struct HomePage;

#[lazy_route]
impl LazyRoute for HomePage {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        let node = NodeRef::<Div>::new();
        let (x, y) = (RwSignal::new(f64::default()), RwSignal::new(f64::default()));

        #[cfg(feature = "hydrate")]
        Effect::new(move |_| {
            if let Err(e) = HomePage::hydrate(node, move |(ev, rect)| {
                let curr_x = ev.client_x() as f64 - rect.left();
                let curr_y = ev.client_y() as f64 - rect.top();

                x.set(curr_x);
                y.set(curr_y);

                leptos::logging::log!("Click at: ({curr_x}, {curr_y})");
            }) {
                leptos::logging::error!("{e}");
            }
        });

        view! {
            <div class="flex flex-col gap-8 justify-center items-center py-12 px-6 min-h-dvh bg-slate-950 text-slate-100">

                <!-- "Header" -->
                <div class="space-y-2 text-center">
                    <h1 class="text-3xl font-bold tracking-tight">"Mouse Position Tracker"</h1>
                    <p class="text-sm text-slate-400">
                        "Click anywhere inside the area to track your coordinates."
                    </p>
                </div>

                <!-- "Coordinates" -->
                <div class="flex gap-6 items-center py-5 px-8 rounded-2xl border shadow-xl border-slate-700 bg-slate-900">

                    <div class="space-y-1 text-center">
                        <p class="text-xs font-semibold tracking-widest uppercase text-slate-400">
                            "X Coordinate"
                        </p>
                        <p class="font-mono text-3xl font-bold tabular-nums text-sky-400">
                            {move || x.get()}
                        </p>
                    </div>

                    <div class="w-px h-12 bg-slate-700"></div>

                    <div class="space-y-1 text-center">
                        <p class="text-xs font-semibold tracking-widest uppercase text-slate-400">
                            "Y Coordinate"
                        </p>
                        <p class="font-mono text-3xl font-bold tabular-nums text-emerald-400">
                            {move || y.get()}
                        </p>
                    </div>
                </div>

                <!-- "Click area" -->
                <div
                    node_ref=node
                    class="flex justify-center items-center w-full max-w-3xl rounded-2xl border-2 border-dashed transition-all duration-200 group h-[30dvh] min-h-48 cursor-crosshair border-slate-600 bg-slate-900/50 hover:border-sky-400 hover:bg-slate-900"
                >
                    <div class="space-y-3 text-center transition-transform duration-200 group-hover:scale-105">
                        <div class="text-4xl">"⊕"</div>
                        <p class="font-semibold text-slate-300">"Click inside this area"</p>
                        <p class="text-xs text-slate-500">
                            "Your mouse coordinates will appear above."
                        </p>
                    </div>
                </div>

                <p class="text-xs text-slate-500">
                    "Coordinates are relative to the browser viewport."
                </p>

            </div>
        }
        .into_any()
    }
}

#[cfg(feature = "hydrate")]
impl HomePage {
    /// Attach a `click` listener to a mounted DOM node.
    ///
    /// The listener closure is kept alive (via `SendWrapper`) and the listener
    /// is removed + the closure dropped on unmount, so we never leak a live
    /// callback that could fire after the component is gone.
    ///
    /// # Type parameters
    /// * `E` — the leptos element type backing the `NodeRef`.
    /// * `F` — the Rust-side handler. It receives both the raw
    ///   `MouseEvent` and the element's `DomRect` (viewport-relative
    ///   bounding box) computed at click time.
    ///
    /// # Returns
    /// `Ok(())` once the listener is registered, or an `Err` if the node is
    /// not yet mounted or `addEventListener` fails.
    fn hydrate<E, F>(node: NodeRef<E>, mut handler: F) -> Result<(), Box<dyn std::error::Error>>
    where
        // `E` is a leptos element type (e.g. `HtmlElement<Div>`).
        E: ElementType,
        // `E::Output` is the concrete DOM element type. It must be:
        //   - `JsCast`   → to downcast to `web_sys::Element` via `unchecked_into`
        //   - `Clone`    → we need to clone it for the closure and keep the original
        //   - `'static`  → it gets captured by a `'static` closure
        //
        // Note: this `Clone` is cheap for `web_sys` types. It clones the
        // underlying JS handle/reference, not the DOM node itself.
        E::Output: JsCast + Clone + 'static,
        // The user-supplied handler. `FnMut` (not `Fn`) so it can hold state
        // across invocations; `'static` because it is moved into a JS closure.
        F: FnMut((web_sys::MouseEvent, DomRect)) + 'static,
    {
        // The node must be mounted before we can attach a listener.
        // `NodeRef::get` returns `None` if the ref has not been resolved yet
        // (e.g. we are still in the first render pass). We surface a helpful
        // error message including the debug repr of the node ref.
        let element = node
            .get()
            .ok_or("node should be mounted before hydrate: {node:#?}")?
            // Widen `E::Output` to the generic DOM `Element` interface so we
            // can call `get_bounding_client_rect`, `add_event_listener_*`, etc.
            .unchecked_into::<web_sys::Element>();

        // The closure below needs an owned element (so it can outlive this
        // function), but we also need the original `element` afterwards to
        // register the listener. Hence the clone.
        //
        // This clone is cheap: `web_sys::Element: Clone` creates another
        // JS handle to the *same* underlying DOM node. It does not deep-clone
        // the DOM subtree, and it does not force layout/style recalculation.
        // So we are just making an O(1) reference clone here.
        let element_for_cb = element.clone();

        // Rust-side handler. This gets called by JS on every click.
        //
        // `Closure::<dyn FnMut(...)>::new` produces a JavaScript-callable
        // function backed by our Rust closure. The closure is kept alive only
        // as long as the `Closure` value itself is alive — hence the
        // `SendWrapper` + `on_cleanup` dance at the end.
        let callback = Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |ev: MouseEvent| {
            // Recompute the bounding box on every click so that layout
            // changes / scrolling between clicks are reflected correctly.
            // `get_bounding_client_rect` returns a viewport-relative rect.
            let rect = element_for_cb.get_bounding_client_rect();
            // Forward both the raw event and the freshly-measured rect to the
            // user-provided handler.
            handler((ev, rect));
        });

        // Register the listener on the element.
        //
        // `callback.as_ref()` yields a `&JsValue`; `unchecked_ref()` reinterprets
        // it as a `&js_sys::Function` **without** moving the `Closure`, so
        // `callback` stays owned by us and remains alive.
        element
            .add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())
            .map_err(|e| format!("`addEventListener` failed: {:#?}", e.as_string()))?;

        // Bundle the element + closure so we can remove the listener and free
        // the JS function on cleanup.
        //
        // `Closure` is `!Send` (it holds a JS function reference), but
        // `on_cleanup` in leptos requires the captured value to be `Send`.
        // `SendWrapper` asserts at runtime that we only ever drop it on the
        // thread it was created on (which is always true in a single-threaded
        // WASM build) — so it is sound here.
        let handle = SendWrapper::new((element, callback));

        // Register teardown. This runs when the owning component is disposed.
        on_cleanup(move || {
            // Order matters: remove the listener first, *then* drop the
            // closure. If we dropped the closure first, the browser could
            // still fire the (now dangling) JS function and we'd call into
            // freed memory.
            let _ = handle
                .0
                .remove_event_listener_with_callback("click", handle.1.as_ref().unchecked_ref());
            // Explicit drop for clarity — releases the underlying JS function.
            drop(handle);
        });

        Ok(())
    }
}
