//! Tells the desktop which parts of the window are private (`Ui::private`), through `ext_surface_capture_control_v1`: a
//! protocol proposed for wayland-protocols (merge request 450), not accepted yet. A desktop without it is told nothing.

use wayland_client::{
    globals::GlobalList,
    protocol::{wl_compositor::WlCompositor, wl_region::WlRegion, wl_surface::WlSurface},
    Dispatch, QueueHandle,
};

pub(crate) mod gen {
    use wayland_client;
    use wayland_client::protocol::*;
    pub mod __interfaces {
        use wayland_client::{backend as wayland_backend, protocol::__interfaces::*};
        wayland_scanner::generate_interfaces!("protocols/ext-surface-capture-control-v1.xml");
    }
    use self::__interfaces::*;
    wayland_scanner::generate_client_code!("protocols/ext-surface-capture-control-v1.xml");
}
pub(crate) use gen::{ext_surface_capture_control_manager_v1::ExtSurfaceCaptureControlManagerV1 as Manager, ext_surface_capture_control_v1::ExtSurfaceCaptureControlV1 as Control};

pub(crate) struct Private {
    control: Control,
    /// what the desktop was told, in whole pixels
    told: Vec<[i32; 4]>,
}

impl Private {
    pub fn bind<D>(globals: &GlobalList, surface: &WlSurface, qh: &QueueHandle<D>) -> Option<Private>
    where
        D: Dispatch<Manager, ()> + Dispatch<Control, ()> + 'static,
    {
        let manager: Manager = globals.bind(qh, 1..=1, ()).ok()?;
        let control = manager.get_surface_capture_control(surface, qh, ());
        manager.destroy();
        Some(Private { control, told: Vec::new() })
    }

    /// The private areas from the next commit on. True when they are not what they were.
    pub fn set<D: Dispatch<WlRegion, ()> + 'static>(&mut self, areas: &[[f32; 4]], compositor: &WlCompositor, qh: &QueueHandle<D>) -> bool {
        let now: Vec<[i32; 4]> = areas.iter().map(whole).collect();
        if now == self.told {
            return false;
        }
        if now.is_empty() {
            self.control.set_exclude_region(None);
        } else {
            let region = compositor.create_region(qh, ());
            for r in &now {
                region.add(r[0], r[1], r[2], r[3]);
            }
            self.control.set_exclude_region(Some(&region));
            region.destroy();
        }
        self.told = now;
        true
    }
}

/// The whole pixels an area touches.
fn whole(r: &[f32; 4]) -> [i32; 4] {
    let (x, y) = (r[0].floor() as i32, r[1].floor() as i32);
    [x, y, (r[0] + r[2]).ceil() as i32 - x, (r[1] + r[3]).ceil() as i32 - y]
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_edge_is_left_out() {
        assert_eq!(super::whole(&[10.6, 0.0, 5.0, 4.2]), [10, 0, 6, 5]);
    }
}
