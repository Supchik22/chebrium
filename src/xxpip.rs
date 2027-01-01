//! The picture-in-picture as a window of a kind of its own: `xx_pip_v1`, the experimental protocol of KWin and Memrium.
//! The desktop puts it in a corner, over everything, and moves and sizes it. It may change; all of the toolkit that knows
//! it is this file. Where there is none, the picture is an overlay or a plain window (`app::pip`).

use smithay_client_toolkit::reexports::protocols::xdg::shell::client::{xdg_surface::XdgSurface, xdg_wm_base::XdgWmBase};
use wayland_client::{
    globals::GlobalList,
    protocol::{wl_seat::WlSeat, wl_surface::WlSurface},
    Dispatch, QueueHandle,
};

mod gen {
    use smithay_client_toolkit::reexports::protocols::xdg::shell::client::*;
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use smithay_client_toolkit::reexports::protocols::xdg::shell::client::__interfaces::*;
        use wayland_client::{backend as wayland_backend, protocol::__interfaces::*};
        wayland_scanner::generate_interfaces!("protocols/xx-pip-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/xx-pip-v1.xml");
}
pub(crate) use gen::{
    xx_pip_shell_v1::XxPipShellV1 as Shell,
    xx_pip_v1::{Event, ResizeEdge, XxPipV1 as Object},
};

/// What the `xdg_surface` of a pip is known by, to tell it from those of the windows.
pub(crate) struct OfPip;

pub(crate) fn bind<D: Dispatch<Shell, ()> + 'static>(globals: &GlobalList, qh: &QueueHandle<D>) -> Option<Shell> {
    globals.bind(qh, 1..=1, ()).ok()
}

pub(crate) struct Pip {
    object: Object,
    xdg: XdgSurface,
    surface: WlSurface,
}

impl Pip {
    pub fn new<D>(shell: &Shell, base: &XdgWmBase, surface: WlSurface, app_id: &str, qh: &QueueHandle<D>) -> Pip
    where
        D: Dispatch<Object, ()> + Dispatch<XdgSurface, OfPip> + 'static,
    {
        let xdg = base.get_xdg_surface(&surface, qh, OfPip);
        let object = shell.get_pip(&xdg, qh, ());
        object.set_app_id(app_id.to_string());
        surface.commit();
        Pip { object, xdg, surface }
    }

    pub fn surface(&self) -> &WlSurface {
        &self.surface
    }

    pub fn drag(&self, seat: &WlSeat, serial: u32) {
        self.object._move(seat, serial);
    }

    /// `edge`: as in xdg-shell, whose numbers it shares.
    pub fn resize(&self, seat: &WlSeat, serial: u32, edge: u32) {
        if let Ok(edge) = ResizeEdge::try_from(edge) {
            self.object.resize(seat, serial, edge);
        }
    }
}

impl Drop for Pip {
    fn drop(&mut self) {
        self.object.destroy();
        self.xdg.destroy();
        self.surface.destroy();
    }
}
