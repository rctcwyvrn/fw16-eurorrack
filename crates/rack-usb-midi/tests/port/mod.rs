//! A pretend USB port with a pretend device. Like the real driver, it tells a waiting reader that
//! the device is gone only after someone has asked for the port's events.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use embassy_futures::yield_now;
use embassy_usb_driver::host::{
    DeviceEvent, HostError, PipeError, SplitInfo, TimeoutConfig, UsbHostAllocator,
    UsbHostController, UsbPipe, pipe,
};
use embassy_usb_driver::{EndpointInfo, Speed};

/// A device with MIDI in and out, like the example in the USB MIDI 1.0 specification.
#[rustfmt::skip]
pub const KORG: &[u8] = &[
    9, 2, 101, 0, 2, 1, 0, 0x80, 50, // two interfaces
    9, 4, 0, 0, 0, 1, 1, 0, 0, // audio control
    9, 0x24, 1, 0, 1, 9, 0, 1, 1,
    9, 4, 1, 0, 2, 1, 3, 0, 0, // MIDI streaming
    7, 0x24, 1, 0, 1, 65, 0,
    6, 0x24, 2, 1, 1, 0, // jacks
    6, 0x24, 2, 2, 2, 0,
    9, 0x24, 3, 1, 3, 1, 2, 1, 0,
    9, 0x24, 3, 2, 4, 1, 1, 1, 0,
    9, 5, 0x02, 2, 64, 0, 0, 0, 0, // to the device
    5, 0x25, 1, 1, 1,
    9, 5, 0x81, 2, 64, 0, 0, 0, 0, // from the device
    5, 0x25, 1, 1, 3,
];

/// A mouse.
#[rustfmt::skip]
pub const MOUSE: &[u8] = &[
    9, 2, 34, 0, 1, 1, 0, 0x80, 50,
    9, 4, 0, 0, 1, 3, 1, 2, 0,
    9, 0x21, 0x11, 1, 0, 1, 0x22, 52, 0,
    7, 5, 0x81, 3, 4, 0, 10,
];

#[derive(Default)]
struct State {
    description: Vec<u8>,
    events: VecDeque<DeviceEvent>,
    transfers: VecDeque<Result<Vec<u8>, PipeError>>,
    gone: bool,
}

#[derive(Clone, Default)]
pub struct Port(Rc<RefCell<State>>);

impl Port {
    pub fn plug_in(&self, description: &[u8]) {
        let mut state = self.0.borrow_mut();
        state.description = description.to_vec();
        state.events.push_back(DeviceEvent::Connected(Speed::Full));
    }

    pub fn pull_out(&self) {
        self.0.borrow_mut().events.push_back(DeviceEvent::Disconnected);
    }

    pub fn event(&self, event: DeviceEvent) {
        self.0.borrow_mut().events.push_back(event);
    }

    /// The device sends one transfer, or fails to.
    pub fn send(&self, transfer: Result<&[u8], PipeError>) {
        self.0.borrow_mut().transfers.push_back(transfer.map(<[u8]>::to_vec));
    }
}

impl UsbHostController<'static> for Port {
    type Allocator = Self;

    fn allocator(&self) -> Self {
        self.clone()
    }

    async fn wait_for_device_event(&mut self) -> DeviceEvent {
        loop {
            let event = self.0.borrow_mut().events.pop_front();
            if let Some(event) = event {
                match event {
                    DeviceEvent::Connected(_) => self.0.borrow_mut().gone = false,
                    DeviceEvent::Disconnected => self.0.borrow_mut().gone = true,
                    _ => {}
                }
                return event;
            }
            yield_now().await;
        }
    }

    async fn bus_reset(&mut self) {}
}

impl UsbHostAllocator<'static> for Port {
    type Pipe<T: pipe::Type, D: pipe::Direction> = Self;

    fn alloc_pipe<T: pipe::Type, D: pipe::Direction>(
        &self,
        _: u8,
        _: &EndpointInfo,
        _: Option<SplitInfo>,
    ) -> Result<Self, HostError> {
        Ok(self.clone())
    }
}

impl<T: pipe::Type, D: pipe::Direction> UsbPipe<T, D> for Port {
    async fn control_in(&mut self, setup: &[u8; 8], buffer: &mut [u8]) -> Result<usize, PipeError>
    where
        T: pipe::IsControl,
        D: pipe::IsIn,
    {
        let device = [18, 1, 0, 2, 0, 0, 0, 64, 0x44, 0x09, 0x15, 0x01, 0, 1, 0, 0, 0, 1];
        let state = self.0.borrow();
        let answer: &[u8] = match (setup[1], setup[3]) {
            (6, 1) => &device,
            (6, 2) => &state.description,
            _ => return Err(PipeError::Stall),
        };
        let count = answer.len().min(buffer.len());
        buffer[..count].copy_from_slice(&answer[..count]);
        Ok(count)
    }

    async fn control_out(&mut self, _: &[u8; 8], _: &[u8]) -> Result<(), PipeError>
    where
        T: pipe::IsControl,
        D: pipe::IsOut,
    {
        Ok(())
    }

    async fn request_in(&mut self, buffer: &mut [u8]) -> Result<usize, PipeError>
    where
        D: pipe::IsIn,
    {
        loop {
            if self.0.borrow().gone {
                return Err(PipeError::Disconnected);
            }
            let transfer = self.0.borrow_mut().transfers.pop_front();
            if let Some(transfer) = transfer {
                let bytes = transfer?;
                buffer[..bytes.len()].copy_from_slice(&bytes);
                return Ok(bytes.len());
            }
            yield_now().await;
        }
    }

    async fn request_out(&mut self, _: &[u8], _: bool) -> Result<(), PipeError>
    where
        D: pipe::IsOut,
    {
        Ok(())
    }

    fn set_timeout(&mut self, _: TimeoutConfig)
    where
        T: pipe::IsControl,
    {
    }

    fn reset_data_toggle(&mut self)
    where
        T: pipe::IsBulkOrInterrupt,
    {
    }
}
