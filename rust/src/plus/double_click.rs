//! Mouse-only inspection. Loaded as a child of viewer::zoom to reuse the private
//! upstream poses, easing curve and frame clock without exporting viewer internals.
use super::*;
use crate::renderer::{CompareScale, CompareView};
use windows::Win32::UI::{
    Input::{
        GetCurrentInputMessageSource, IMDT_MOUSE, IMDT_UNAVAILABLE, INPUT_MESSAGE_SOURCE,
        Pointer::GetPointerType,
    },
    WindowsAndMessaging::{POINTER_INPUT_TYPE, PT_MOUSE},
};

type Point = (f64, f64);

#[derive(Clone, Default)]
pub(in crate::viewer) struct Mouse(Rc<Cell<Option<(u32, Point)>>>);

impl Mouse {
    pub(in crate::viewer) fn press(&self, p: PointerEventInfo) {
        self.0
            .set(mouse_left_press(p).then_some((p.pointer_id, (p.x, p.y))));
    }

    pub(in crate::viewer) fn release(&self, p: PointerEventInfo) {
        if self.0.get().is_some_and(|(id, _)| id == p.pointer_id) {
            self.0.set(Some((p.pointer_id, (p.x, p.y))));
        }
    }

    pub(in crate::viewer) fn take(&self) -> Option<Point> {
        self.0.take().map(|(_, point)| point)
    }
}

fn mouse_left_press(pointer: PointerEventInfo) -> bool {
    if !pointer.is_left_button_pressed
        || pointer.is_right_button_pressed
        || pointer.is_middle_button_pressed
    {
        return false;
    }

    // Reactor's routed press still runs in native input delivery. Its
    // DoubleTapped callback only supplies (), after the input has been queued.
    let mut source = INPUT_MESSAGE_SOURCE::default();
    if unsafe { GetCurrentInputMessageSource(&mut source) }.is_ok()
        && source.deviceType != IMDT_UNAVAILABLE
    {
        return source.deviceType == IMDT_MOUSE;
    }

    let mut pointer_type = POINTER_INPUT_TYPE::default();
    unsafe { GetPointerType(pointer.pointer_id, &mut pointer_type) }.is_ok()
        && pointer_type == PT_MOUSE
}

pub(in crate::viewer) struct Restore {
    zoom: Zoom,
    anchor: (f32, f32),
    anchor_reference: bool,
}

// A and B can have different Fit/Fill scales. Use a second upstream transition
// only for the reference pane. Both panes share the same presentation time.
pub(super) struct ReferenceMotion {
    path: Transition,
    displayed: f32,
    anchor_reference: bool,
}

impl ReferenceMotion {
    fn new(main: Transition, from: f32, to: f32, anchor_reference: bool) -> Self {
        let reference_pose = |b: Pose, scale: f32| Pose {
            scale,
            pan: (b.pan.0 * scale / b.scale, b.pan.1 * scale / b.scale),
        };
        Self {
            path: Transition {
                start: main.start,
                from: reference_pose(main.from, from),
                to: reference_pose(main.to, to),
            },
            displayed: from,
            anchor_reference,
        }
    }
}

impl Motion {
    pub(super) fn sample(&mut self, now: Instant) -> (Pose, bool) {
        let mut frame = self.path.sample(now);
        let Some(reference) = &mut self.reference else {
            return (frame, frame != self.path.to);
        };
        let a = reference.path.sample(now);
        reference.displayed = a.scale;
        let moving = frame != self.path.to || a != reference.path.to;
        if moving && reference.anchor_reference {
            // A was clicked. Convert its interpolated pan back to B's units.
            frame.pan = (
                a.pan.0 * frame.scale / a.scale,
                a.pan.1 * frame.scale / a.scale,
            );
        }
        (frame, moving)
    }
}

impl Viewer {
    fn animated_reference(&self) -> Option<f32> {
        self.zoom_motion
            .as_ref()?
            .reference
            .as_ref()
            .map(|r| r.displayed)
    }

    pub(in crate::viewer) fn compare_scale(&self) -> CompareScale {
        if let Some(scale) = self.animated_reference() {
            return CompareScale::Transition(scale);
        }
        match self.magnification {
            Zoom::Fit => CompareScale::Fit,
            Zoom::Fill => CompareScale::Fill,
            _ => CompareScale::Pixels,
        }
    }

    pub(in crate::viewer) fn canvas_double_tap(
        &mut self,
        point: Option<Point>,
        ctx: &ComponentContext<Self>,
    ) -> Result<(), String> {
        if self.controls.prefs.plus.double_click_zoom
            && self.crop.is_none()
            && !self.live.active()
            && let Some(point) = point
        {
            return self.double_click_zoom(point);
        }
        self.double_click_restore = None;
        self.handle(Message::Action(Action::Scale(Zoom::Fit)), ctx)
    }

    pub(in crate::viewer) fn double_click_zoom(&mut self, point: Point) -> Result<(), String> {
        if self.current.is_none()
            || self.loading
            || self.peeking()
            || self.viewport.0 <= 0.
            || self.viewport.1 <= 0.
        {
            return Ok(());
        }

        // Reverse from the last presented frame, even during a rapid second double-click.
        let reference = self.animated_reference();
        self.interrupt_zoom();
        let Some(renderer) = self.renderer.as_ref() else {
            return Ok(());
        };
        let Some(scales) = renderer.scales() else {
            return Ok(());
        };
        let from = Pose {
            scale: self.magnification.scale(scales),
            pan: renderer.pan(),
        };
        let left = point.0 < self.viewport.0 / 2.;
        let anchor_reference = self.pair_view() == Some(CompareView::Side)
            && self
                .double_click_restore
                .as_ref()
                .map_or(left, |r| r.anchor_reference);
        let (next, pan, restore) = if let Some(previous) = &self.double_click_restore {
            let pan = renderer.pan_for_anchor(previous.anchor, previous.zoom.scale(scales));
            (previous.zoom, pan, None)
        } else {
            let next = Zoom::Pixels(1.);
            let pan = if self.comparing() {
                self.pair_zoom_pan(next, point, point, left)
                    .unwrap_or(from.pan)
            } else {
                let anchor = (
                    (point.0 / self.viewport.0) as f32 - 0.5,
                    (point.1 / self.viewport.1) as f32 - 0.5,
                );
                from.anchored(1., anchor).pan
            };
            let previous = Restore {
                zoom: self.magnification,
                anchor: renderer.view_anchor(from.scale),
                anchor_reference,
            };
            (next, pan, Some(previous))
        };

        let path = Transition {
            start: self.frame_now(),
            from,
            to: Pose {
                scale: next.scale(scales),
                pan,
            },
        };
        let reference = renderer.reference_scales().map(|s| {
            ReferenceMotion::new(
                path,
                reference.unwrap_or_else(|| self.magnification.scale(s)),
                next.scale(s),
                anchor_reference,
            )
        });
        self.locked_anchor = None;
        self.error = None;
        self.magnification = next;
        self.zoom_motion = Some(Motion {
            path,
            first_presentation: path.start + FRAME_DELAY,
            displayed: from.scale,
            reference,
        });
        self.zoom_frame()?;
        self.double_click_restore = restore;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_panes_animate_from_their_own_fit_and_restore_the_original_view() {
        let mut viewer = crate::viewer::compare::tests::paired_viewer();
        let point = (90., 45.);
        let start = Instant::now();
        viewer.animations_enabled = true;
        viewer.frame_now = Some(start);
        viewer.double_click_zoom(point).unwrap();
        viewer.frame_now = Some(start + ZOOM_DURATION / 2);
        viewer.zoom_frame().unwrap();
        let CompareScale::Transition(a) = viewer.compare_scale() else {
            panic!("the reference pane must animate from its own fit scale");
        };
        assert_eq!(a, 0.9375);
        assert_eq!(viewer.zoom_percent(), 90.625);
        let r = viewer.renderer.as_ref().unwrap();
        let anchor = r.view_anchor(viewer.zoom() * r.scales().unwrap().0);
        assert!((anchor.0 * 2. * a - (0.25 - 0.5 * a)).abs() < 1e-6);
        viewer.frame_now = Some(start + ZOOM_DURATION);
        viewer.zoom_frame().unwrap();
        assert_eq!(viewer.switch_anchor(), Some((-0.125, 0.0625)));
        assert_eq!(viewer.drag_delta(12., 6., true), (0.2, 0.1));
        assert_eq!(viewer.drag_delta(12., 6., false), (0.1, 0.05));
        viewer.double_click_zoom((30., 80.)).unwrap();
        assert_eq!(viewer.magnification, Zoom::Fit);
        assert!(matches!(viewer.compare_scale(), CompareScale::Transition(s) if s > 0.5 && s < 1.));
        viewer.frame_now = Some(start + ZOOM_DURATION * 2);
        viewer.zoom_frame().unwrap();
        assert!(matches!(viewer.compare_scale(), CompareScale::Fit));
        assert_eq!(viewer.switch_anchor(), Some((0., 0.)));
        // B has twice the resolution of A. Use B's local coordinates and scale.
        viewer.double_click_zoom((210., 45.)).unwrap();
        assert_eq!(viewer.magnification, Zoom::Pixels(1.));
        assert!(viewer.zoom_motion.is_some());
        viewer.frame_now = Some(start + ZOOM_DURATION * 3);
        viewer.zoom_frame().unwrap();
        assert_eq!(viewer.switch_anchor(), Some((-0.1875, 0.09375)));
        viewer.double_click_zoom(point).unwrap();
        assert_eq!(viewer.magnification, Zoom::Fit);
        assert_eq!(viewer.switch_anchor(), Some((0., 0.)));
        viewer.double_click_zoom(point).unwrap();
        viewer.exit_comparison().unwrap();
        assert!(viewer.double_click_restore.is_none());
    }

    #[test]
    fn mouse_inspection_restores_a_manual_zoom_and_pan() {
        use crate::decode::{Image, Pixels};

        let mut renderer = Renderer::new(240, 120).unwrap();
        renderer
            .load(&Image {
                width: 480,
                height: 480,
                has_alpha: false,
                pixels: Pixels::Rgba8(vec![255; 480 * 480 * 4]),
            })
            .unwrap();
        let mut viewer = Viewer {
            current: Some(Key::read(std::env::current_exe().unwrap()).unwrap()),
            viewport: (240., 120.),
            renderer: Some(renderer),
            animations_enabled: true,
            ..Viewer::default()
        };
        viewer
            .set_zoom_target(false, Zoom::Pixels(0.75), (0.2, -0.1))
            .unwrap();
        let original_pan = viewer.renderer.as_ref().unwrap().pan();
        assert_ne!(original_pan, (0., 0.));

        let start = Instant::now();
        viewer.frame_now = Some(start);
        viewer.double_click_zoom((198., 35.)).unwrap();
        assert_eq!(viewer.magnification, Zoom::Pixels(1.));
        assert!((75.0..100.0).contains(&viewer.zoom_percent()));
        viewer.frame_now = Some(start + ZOOM_DURATION / 2);
        viewer.zoom_frame().unwrap();
        assert_eq!(viewer.zoom_percent(), 96.875);
        viewer.frame_now = Some(start + ZOOM_DURATION);
        viewer.zoom_frame().unwrap();
        assert_eq!(viewer.zoom_percent(), 100.);
        assert!(viewer.zoom_motion.is_none());
        let renderer = viewer.renderer.as_mut().unwrap();
        assert_ne!(renderer.pan(), original_pan);
        renderer.pan_by(-0.1, 0.2);
        viewer.draw().unwrap();

        viewer.double_click_zoom((30., 80.)).unwrap();
        assert_eq!(viewer.magnification, Zoom::Pixels(0.75));
        assert!((75.0..100.0).contains(&viewer.zoom_percent()));
        viewer.frame_now = Some(start + ZOOM_DURATION * 2);
        viewer.zoom_frame().unwrap();
        assert!(viewer.zoom_motion.is_none());
        assert_eq!(viewer.zoom_percent(), 75.);
        let restored_pan = viewer.renderer.as_ref().unwrap().pan();
        assert!((restored_pan.0 - original_pan.0).abs() < 1e-6);
        assert!((restored_pan.1 - original_pan.1).abs() < 1e-6);

        // Reverse before the next animation finishes, without snapping to 100%.
        viewer.double_click_zoom((150., 60.)).unwrap();
        let first = viewer.zoom_percent();
        viewer.double_click_zoom((150., 60.)).unwrap();
        assert!(viewer.zoom_percent() > 75. && viewer.zoom_percent() < first);
        viewer.frame_now = Some(start + ZOOM_DURATION * 3);
        viewer.zoom_frame().unwrap();
        assert_eq!(viewer.zoom_percent(), 75.);

        viewer.animations_enabled = false;
        viewer.double_click_zoom((150., 60.)).unwrap();
        assert!(viewer.zoom_motion.is_none());
        assert_eq!(viewer.zoom_percent(), 100.);
        viewer.double_click_zoom((150., 60.)).unwrap();
        assert_eq!(viewer.zoom_percent(), 75.);
    }
}
