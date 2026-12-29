use device_envoy_core::{
    UnwrapInfallible,
    button::Button,
    cyd::{
        Cyd, CydDisplay, CydTouch, SCREEN_PIXELS,
        display::{CydFrame, DrawItem, GetPixel, Image565Fixed, Image565View, Orientation, tga},
        touch::TouchEvent,
    },
    flash_block::FlashBlock,
};
use embassy_time::Timer;
use embedded_graphics::{
    Drawable,
    geometry::{Point, Size},
    mono_font::{MonoFont, ascii::FONT_9X15_BOLD},
    pixelcolor::Rgb888,
    prelude::{Primitive, WebColors},
    primitives::{Line, PrimitiveStyle, Rectangle},
};

use crate::app::Page::StartUp;

pub const ORIENTATION: Orientation = Orientation::Portrait;
pub const BACKGROUND_COLOR: Rgb888 = Rgb888::CSS_BLANCHED_ALMOND;
pub const FOREGROUND_COLOR: Rgb888 = Rgb888::new(39, 28, 23); // dark brown
pub const FONT: MonoFont<'static> = FONT_9X15_BOLD;

const PAGE_TURN_RECTANGLE: Rectangle = Rectangle::new(Point::new(270, 0), Size::new(50, 45));
const BRUSH_WIDTH: u32 = 7;

const MAYDAY_LOGO: Image565View = {
    const IMAGE: Image565Fixed<240, 320, SCREEN_PIXELS> = tga!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/mayday.tga"
    ))
    .to_565();
    IMAGE.view()
};

pub async fn run<CydDevice, ButtonDevice, FlashBlockDevice, AppError>(
    cyd: &mut CydDevice,
    calibration_button: &ButtonDevice,
    page_flash_block: &mut FlashBlockDevice,
) -> Result<Exit, AppError>
where
    CydDevice: Cyd,
    ButtonDevice: Button,
    FlashBlockDevice: FlashBlock,
    AppError: From<CydDevice::Error> + From<FlashBlockDevice::Error>,
{
    // Split the CYD into its display and touch components.
    let (display, touch) = cyd.parts();

    let mut frame = display.full_frame_mut();

    let mut page = Page::StartUp;

    // Draw the first page's bitmap to the frame buffer.
    DrawItem::Bitmap {
        view: page.bitmap(),
        top_left: Point::zero(),
    }
    .draw(&mut frame);

    // Optionally, write text to the frame buffer.
    // frame.write_text("Device Envoy Paint Book");

    // Send the frame buffer to the device.
    frame.flush().await?;

    // Start the "game" loop.
    loop {
        // User must always be able to recalibrate the touch screen.
        // If the user presses the button on the back of the CYD, exit this function
        // and return to the hardware-specific caller.
        if calibration_button.is_pressed() {
            return Ok(Exit::CalibrationRequested);
        }

        // Read the next touch event if any. This never blocks; it returns immediately.
        // Use a match statement to handle the different types of touch events.
        match touch.try_read()? {
            Some(TouchEvent::Down { point: _}) => {
                page.next();
            }
            // When there is no new touch input,
            None | _ => {
                // Avoid repeatedly flushing the display while idle.
                Timer::after_millis(16).await;
                continue;
            }
        }

        // Flush the frame buffer to the display.
        frame.flush().await?;
    }
}

#[derive(Clone, Copy, Debug, Default, serde::Deserialize, serde::Serialize)]
enum Page {
    #[default]
    StartUp,
    APScanner,
}

impl Page {
    fn next(self) -> Self {
        match self {
            Self::StartUp => Self::StartUp,
            Self::APScanner => Self::APScanner,
        }
    }

    fn bitmap(self) -> Image565View {
        match self {
            Self::StartUp => MAYDAY_LOGO,
            Self::APScanner => MAYDAY_LOGO,
        }
    }
}

#[derive(Debug)]
pub enum Exit {
    CalibrationRequested,
}
