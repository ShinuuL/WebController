use std::io;

use evdev::{
    AbsInfo, AbsoluteAxisCode, AttributeSet, BusType, EventType, InputEvent, InputId, KeyCode,
    SynchronizationCode, UinputAbsSetup, uinput::VirtualDevice,
};

pub const PAD_NAME: &str = "Microsoft X-Box 360 pad";
const VENDOR: u16 = 0x045e;
const PRODUCT: u16 = 0x028e;
const VERSION: u16 = 0x0110;

const KEYS: &[(&str, KeyCode)] = &[
    ("BTN_SOUTH", KeyCode::BTN_SOUTH),
    ("BTN_EAST", KeyCode::BTN_EAST),
    ("BTN_NORTH", KeyCode::BTN_NORTH),
    ("BTN_WEST", KeyCode::BTN_WEST),
    ("BTN_TL", KeyCode::BTN_TL),
    ("BTN_TR", KeyCode::BTN_TR),
    ("BTN_SELECT", KeyCode::BTN_SELECT),
    ("BTN_START", KeyCode::BTN_START),
    ("BTN_MODE", KeyCode::BTN_MODE),
    ("BTN_THUMBL", KeyCode::BTN_THUMBL),
    ("BTN_THUMBR", KeyCode::BTN_THUMBR),
];

const AXES: &[(&str, AbsoluteAxisCode, i32, i32)] = &[
    ("ABS_X", AbsoluteAxisCode::ABS_X, -32_768, 32_767),
    ("ABS_Y", AbsoluteAxisCode::ABS_Y, -32_768, 32_767),
    ("ABS_RX", AbsoluteAxisCode::ABS_RX, -32_768, 32_767),
    ("ABS_RY", AbsoluteAxisCode::ABS_RY, -32_768, 32_767),
    ("ABS_Z", AbsoluteAxisCode::ABS_Z, 0, 255),
    ("ABS_RZ", AbsoluteAxisCode::ABS_RZ, 0, 255),
    ("ABS_HAT0X", AbsoluteAxisCode::ABS_HAT0X, -1, 1),
    ("ABS_HAT0Y", AbsoluteAxisCode::ABS_HAT0Y, -1, 1),
];

pub struct Pad {
    device: VirtualDevice,
}

impl Pad {
    pub fn new() -> io::Result<Self> {
        let mut keys = AttributeSet::<KeyCode>::new();
        for (_, key) in KEYS {
            keys.insert(*key);
        }

        let mut builder = VirtualDevice::builder()?
            .name(PAD_NAME)
            .input_id(InputId::new(BusType::BUS_USB, VENDOR, PRODUCT, VERSION))
            .with_keys(&keys)?;

        for (_, axis, min, max) in AXES {
            let setup = UinputAbsSetup::new(*axis, AbsInfo::new(0, *min, *max, 0, 0, 0));
            builder = builder.with_absolute_axis(&setup)?;
        }

        Ok(Self {
            device: builder.build()?,
        })
    }

    /// Envia um evento; `kind` é "key" ou "abs". Código desconhecido devolve false.
    pub fn send(&mut self, kind: &str, code: &str, value: i32) -> io::Result<bool> {
        let event = match kind {
            "key" => KEYS
                .iter()
                .find(|(name, _)| *name == code)
                .map(|(_, key)| InputEvent::new(EventType::KEY.0, key.0, value.clamp(0, 1))),
            "abs" => AXES
                .iter()
                .find(|(name, _, _, _)| *name == code)
                .map(|(_, axis, min, max)| {
                    InputEvent::new(EventType::ABSOLUTE.0, axis.0, value.clamp(*min, *max))
                }),
            _ => None,
        };
        let Some(event) = event else {
            return Ok(false);
        };
        self.device.emit(&[event, syn()])?;
        Ok(true)
    }

    /// Solta tudo: evita botão preso quando o celular cai.
    pub fn release_all(&mut self) -> io::Result<()> {
        let mut events = Vec::new();
        for (_, key) in KEYS {
            events.push(InputEvent::new(EventType::KEY.0, key.0, 0));
        }
        for (_, axis, _, _) in AXES {
            events.push(InputEvent::new(EventType::ABSOLUTE.0, axis.0, 0));
        }
        events.push(syn());
        self.device.emit(&events)
    }
}

fn syn() -> InputEvent {
    InputEvent::new(
        EventType::SYNCHRONIZATION.0,
        SynchronizationCode::SYN_REPORT.0,
        0,
    )
}
