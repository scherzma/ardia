use ardia_platform::HostWindowHandle;

pub(crate) struct PageHold;

impl PageHold {
    pub(crate) fn begin(_owner: HostWindowHandle, _frame: ardia_engine::Rect) -> Self {
        Self
    }
}
