//! `KY7xxx` — transport, connections and dedicated server.

use crate::ErrorInfo;

/// The client could not reach the server.
pub const CONNECTION_FAILED: ErrorInfo = ErrorInfo::new(
    7001,
    "Could not connect to the server",
    "Check the address and port, that the server is running, and that the firewall allows UDP on that port.",
);
/// The server address could not be parsed or resolved.
pub const INVALID_ADDRESS: ErrorInfo =
    ErrorInfo::new(7002, "Invalid server address", "Use the form `host:port`, e.g. `127.0.0.1:7777`.");
/// A received message could not be decoded.
pub const MESSAGE_DECODE_FAILED: ErrorInfo = ErrorInfo::new(
    7003,
    "Network message could not be decoded",
    "Client and server must be built from the same game version; rebuild both.",
);
/// The server port is already in use.
pub const PORT_IN_USE: ErrorInfo = ErrorInfo::new(
    7004,
    "Server port already in use",
    "Stop the other process using the port or start the server with another `--port`.",
);
/// The connection timed out.
pub const CONNECTION_TIMED_OUT: ErrorInfo = ErrorInfo::new(
    7005,
    "Connection timed out",
    "The other side stopped responding; check the network and reconnect.",
);

/// Every entry of this domain.
pub const ALL: &[&ErrorInfo] =
    &[&CONNECTION_FAILED, &INVALID_ADDRESS, &MESSAGE_DECODE_FAILED, &PORT_IN_USE, &CONNECTION_TIMED_OUT];
