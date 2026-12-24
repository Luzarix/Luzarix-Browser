//! What a connection needs of its transport — whole messages in, whole messages out — and the line form of the local
//! endpoint. The WebSocket form is [`crate::network`]'s.

use std::future::Future;
use std::io;

use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, BufReader, ReadHalf, WriteHalf};

use crate::framing::{FrameError, read_line};

/// Why a connection ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum End {
    /// The client left, or the transport failed.
    Left,
    /// A message over the size limit.
    TooLong,
    /// The first request of a network client was not a valid `session.hello` with the token.
    Refused,
    /// A network client sent no `session.hello` in time.
    Silent,
    /// The token of the connection is not valid any more.
    Revoked,
    /// The service stops listening.
    Stopped,
}

/// Messages of the client.
pub(crate) trait Incoming: Send {
    /// The next message; `Ok(None)` when the client left.
    fn next(&mut self) -> impl Future<Output = Result<Option<Vec<u8>>, FrameError>> + Send;
}

/// Messages to the client.
pub(crate) trait Outgoing: Send + 'static {
    /// Sends a message made by [`crate::framing::encode`].
    fn send(&mut self, line: Vec<u8>) -> impl Future<Output = io::Result<()>> + Send;

    /// Asks the client for a sign of life, where the transport can.
    fn ping(&mut self) -> impl Future<Output = io::Result<()>> + Send;

    /// Says goodbye, where the transport can.
    fn close(&mut self, end: End) -> impl Future<Output = ()> + Send;
}

/// Lines read from a stream.
#[derive(Debug)]
pub(crate) struct LineReader<S>(BufReader<ReadHalf<S>>);

/// Lines written to a stream.
#[derive(Debug)]
pub(crate) struct LineWriter<S>(WriteHalf<S>);

/// Both halves of a stream of lines.
pub(crate) fn lines<S: AsyncRead + AsyncWrite>(stream: S) -> (LineReader<S>, LineWriter<S>) {
    let (reader, writer) = tokio::io::split(stream);
    (LineReader(BufReader::new(reader)), LineWriter(writer))
}

impl<S: AsyncRead + Send> Incoming for LineReader<S> {
    async fn next(&mut self) -> Result<Option<Vec<u8>>, FrameError> {
        read_line(&mut self.0).await
    }
}

impl<S: AsyncWrite + Send + 'static> Outgoing for LineWriter<S> {
    async fn send(&mut self, line: Vec<u8>) -> io::Result<()> {
        self.0.write_all(&line).await
    }

    async fn ping(&mut self) -> io::Result<()> {
        Ok(())
    }

    async fn close(&mut self, _end: End) {}
}
