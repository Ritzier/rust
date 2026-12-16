use leptos::prelude::*;

pub fn use_raf_fn(
    callback: impl Fn() + 'static,
    immediate: bool,
) -> Pausable<impl Fn() + Clone + Send + Sync, impl Fn() + Clone + Send + Sync> {
    let (is_active, set_active) = signal(false);

    cfg_select! {
        feature = "hydrate" => {
            use std::cell::{Cell, RefCell};
            use std::rc::Rc;

            use leptos::wasm_bindgen::{JsCast, closure::Closure};
            use send_wrapper::SendWrapper;

            let raf_handle = Rc::new(Cell::new(None::<i32>));
            let loop_ref: Rc<RefCell<Box<dyn Fn()>>> =
                Rc::new(RefCell::new(Box::new(|| {})));

            let request_next_frame = {
                let loop_ref = Rc::clone(&loop_ref);
                let raf_handle = Rc::clone(&raf_handle);

                move || {
                    let loop_ref = Rc::clone(&loop_ref);

                    raf_handle.set(
                        window()
                            .request_animation_frame(
                                Closure::once_into_js(move || {
                                    loop_ref.borrow()();
                                })
                                .as_ref()
                                .unchecked_ref(),
                            )
                            .ok(),
                    );
                }
            };

            let loop_fn = {
                let request_next_frame = request_next_frame.clone();

                move || {
                    if !is_active.try_get_untracked().unwrap_or_default() {
                        return;
                    }

                    callback();

                    request_next_frame();
                }
            };

            let _ = loop_ref.replace(Box::new(loop_fn));

            let resume = {
                let wrapped = SendWrapper::new(move || {
                    if !is_active.get_untracked() {
                        set_active.set(true);
                        request_next_frame();
                    }
                });
                move || wrapped()
            };

            let pause = {
                let wrapped = SendWrapper::new(move || {
                    set_active.set(false);

                    if let Some(handle) = raf_handle.get() {
                        let _ = window().cancel_animation_frame(handle);
                    }
                    raf_handle.set(None);
                });
                move || wrapped()
            };

            if immediate {
                resume();
            }

            on_cleanup({
                let pause = pause.clone();
                move || pause()
            });

            Pausable { is_active, pause, resume }
        }

        _ => {
            // Without hydration there is no `window`/`requestAnimationFrame`,
            // so the callback can never run. We only need the active-state
            // bookkeeping so the returned `Pausable` keeps a consistent API.
            let _ = callback;

            let resume = move || set_active.set(true);
            let pause = move || set_active.set(false);

            if immediate {
                resume();
            }

            on_cleanup({
                move || pause()
            });

            Pausable {is_active, pause, resume}
        }
    }
}

/// Pausable effect
#[derive(Clone)]
pub struct Pausable<PauseFn, ResumeFn>
where
    PauseFn: Fn() + Clone + Send + Sync,
    ResumeFn: Fn() + Clone + Send + Sync,
{
    /// A Signal that indicates whether a pausable instance is active. `false` when paused.
    pub is_active: ReadSignal<bool>,

    /// Temporarily pause the effect from executing
    pub pause: PauseFn,

    /// Resume the effect
    pub resume: ResumeFn,
}
