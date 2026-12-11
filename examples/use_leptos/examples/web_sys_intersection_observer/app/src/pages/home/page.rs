use leptos::{html::Div, prelude::*};
use leptos_router::{LazyRoute, lazy_route};

#[cfg(feature = "hydrate")]
use leptos::{
    html::ElementType,
    wasm_bindgen::{JsCast, closure::Closure},
};

#[cfg(feature = "hydrate")]
use send_wrapper::SendWrapper;
pub struct HomePage;

#[lazy_route]
impl LazyRoute for HomePage {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        let div = NodeRef::<Div>::new();
        let visible = RwSignal::new(false);

        #[cfg(feature = "hydrate")]
        Effect::new(move |_| {
            if let Err(e) = HomePage::hydrate(div, visible) {
                leptos::logging::error!("{e}");
            }
        });

        Effect::new(move |_| {
            leptos::logging::log!("Visible: {}", visible.get());
        });

        view! {
            <div class="sticky top-4 z-50">
                "Visible: "
                <span
                    class="bold"
                    class=("text-blue-500", move || visible.get())
                    class=("text-red-500", move || !visible.get())
                >
                    {move || { visible.get() }}
                </span>
            </div>

            <div class="flex justify-center items-center h-[120dvh]">"Scroll down"</div>

            <div
                class="flex justify-center items-center border-2 border-dashed h-[40dvh]"
                node_ref=div
            >
                "Here am I"
            </div>

            <div class="flex justify-center items-center h-[120dvh]">"End"</div>
        }
        .into_any()
    }
}

#[cfg(feature = "hydrate")]
impl HomePage {
    /// Attach an `IntersectionObserver` to the given node so that the `visible`
    /// signal reflects whether the element is currently intersecting the viewport.
    ///
    /// Intended to be called once during hydration, after the node is mounted
    fn hydrate<E>(
        node: NodeRef<E>,
        visible: RwSignal<bool>,
    ) -> Result<(), Box<dyn std::error::Error>>
    where
        E: ElementType,
        E::Output: JsCast + Clone + 'static,
    {
        use web_sys::{
            IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, js_sys,
        };

        // The node must already be mounted in the DOM; bail out if it isn't
        let element = node
            .get()
            .ok_or("node should be mounted before hydrate: {node:#?}")?
            // Erase the concrete element type; `IntersectionObserver::observe`
            // only needs a generic `web_sys::Element`
            .unchecked_into::<web_sys::Element>();

        // Callbcak invoked by the browser whenever intersection changes.
        // `Closure::new` keeps the `Rust` closure alvie so `JS` can call it.
        let callback = Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new(
            move |entries: js_sys::Array, _observer: IntersectionObserver| {
                // Treat the element as visible if *any* entry reports intersection
                // (there is usually just one entry per observation cycle)
                let next_visible = entries.iter().any(|e| {
                    e.unchecked_into::<IntersectionObserverEntry>()
                        .is_intersecting()
                });

                // Only write to the signal when the value actually changes,
                // to avoid unnecessary reactive updates / ren-renders.
                if visible.get_untracked() != next_visible {
                    visible.set(next_visible);
                }
            },
        );

        // Default options: root = viewport, threhold = 0, no rootMargin
        let options = IntersectionObserverInit::new();
        let observer =
            IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options)
                .map_err(|e| {
                    format!(
                        "failed to create `IntersectionObserver`: {:#?}",
                        e.as_string()
                    )
                })?;

        // Start observing the mounted element.
        observer.observe(&element);

        // Bundle the observer and its callback together so the closure isn't
        // dropped (which would invalidate the JS callback). `SendWrapper` lets
        // us move them into the cleanup closure under Leptos' contraints
        let handle = SendWrapper::new((observer, callback));

        // Disconnect the observer and free the JS closure when the component
        // is unmounted, preventing leaks and stray callbacks
        on_cleanup(move || {
            handle.0.disconnect();
            drop(handle);
        });

        Ok(())
    }
}
