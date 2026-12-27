use std::io;

use inkswitch_core::{Profile, UsbId};
use serialport::SerialPortType;

/// A serial port on USB that the system lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Port {
    /// The system's name for it.
    pub name: String,
    /// What is connected to it.
    pub usb: UsbId,
}

/// Why there is no port to use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NoPort {
    /// No reader is connected, or it does not show itself.
    None,
    /// More than one, by name.
    Many(Vec<String>),
    /// The port that was asked for is not one of a reader.
    NotAReader(String),
}

/// The ports that the system lists. Opens none.
///
/// # Errors
/// If the system cannot list them.
pub fn list() -> io::Result<Vec<Port>> {
    let ports = serialport::available_ports().map_err(io::Error::other)?;
    let usb = ports.into_iter().filter_map(|p| match p.port_type {
        // macOS lists each device twice. The one named tty waits for a signal that a reader never sends.
        SerialPortType::UsbPort(_) if p.port_name.starts_with("/dev/tty.") => None,
        SerialPortType::UsbPort(u) => Some(Port { name: p.port_name, usb: UsbId { vendor: u.vid, product: u.pid } }),
        _ => None,
    });
    Ok(usb.collect())
}

/// The one port with a reader, or the one that was asked for, if a reader is what the system lists there.
pub(crate) fn choose<'a>(ports: &'a [Port], wanted: Option<&str>, profiles: &[Profile]) -> Result<&'a Port, NoPort> {
    let readers: Vec<&Port> = ports.iter().filter(|p| profiles.iter().any(|f| f.usb == p.usb)).collect();
    if let Some(name) = wanted {
        return readers.into_iter().find(|p| p.name == name).ok_or_else(|| NoPort::NotAReader(name.to_owned()));
    }
    match readers[..] {
        [] => Err(NoPort::None),
        [port] => Ok(port),
        _ => Err(NoPort::Many(readers.iter().map(|p| p.name.clone()).collect())),
    }
}
