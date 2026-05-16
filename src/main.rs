mod app;
mod camera;
mod renderer;
mod robot;
mod world;

use web_time::Duration;
use winit::event_loop::EventLoop;

use crate::app::*;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

fn main() {
    #[cfg(target_arch = "wasm32")]
    {
        std::panic::set_hook(Box::new(console_error_panic_hook::hook));
        console_log::init_with_level(log::Level::Warn).expect("Logger Fehler");
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        env_logger::init();
    }

    let event_loop: EventLoop<CustomEvent> = EventLoop::with_user_event().build().unwrap();
    let proxy = event_loop.create_proxy();

    #[cfg(not(target_arch = "wasm32"))]
    {
        let thread_proxy = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(2));
            let _ = thread_proxy.send_event(CustomEvent::Timer);
        });
    }

    let mut app = App::new(proxy);

    let _ = event_loop.run_app(&mut app);
}
