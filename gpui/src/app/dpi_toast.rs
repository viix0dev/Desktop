//! Shows the on-screen card when a mouse changes DPI with its own button.
//! Follows the game toast's switch: overlay off means nothing on the screen.

use super::*;

impl AppView {
    pub(super) fn watch_dpi_changes(&mut self, cx: &mut Context<Self>) {
        let service = self.hid_service();
        cx.spawn(async move |view, cx| loop {
            let Ok(Ok(change)) = service.next_dpi_change().await else {
                // The runtime stopped or the call failed; do not spin on it.
                cx.background_executor().timer(std::time::Duration::from_secs(5)).await;
                continue;
            };
            let shown = view.update(cx, |v: &mut Self, cx| {
                if let (Some(dpi), Some(Tile { status: TileStatus::Connected(r), .. })) =
                    (change.dpi, v.devices.tiles.iter_mut().find(|t| t.key == change.key))
                {
                    r.dpi = Some(dpi as f64);
                    r.dpi_y = Some(dpi as f64);
                    v.refresh_obs();
                    cx.notify();
                }
                if !v.settings.overlay_enabled {
                    return;
                }
                let name = v.devices.tiles.iter().find(|t| t.key == change.key).map(|t| t.name.clone());
                let corner = v.settings.overlay_corner;
                v.overlay = crate::overlay::show_dpi(cx, v.overlay.take(), name, change.dpi, change.stage, corner);
            });
            if shown.is_err() {
                return;
            }
        })
        .detach();
    }
}
