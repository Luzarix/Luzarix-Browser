//! A stream that sends what was written before it waits for an answer. Streams in Tor gather bytes until a cell is full or
//! they are told to send; whoever writes a question into a TCP connection and reads the answer tells them nothing.

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

/// `inner`, prompt.
#[derive(Debug)]
pub(crate) struct Prompt<S> {
    inner: S,
    /// Something was written since the last flush.
    waits: bool,
}

impl<S> Prompt<S> {
    pub(crate) fn of(inner: S) -> Prompt<S> {
        Prompt {
            inner,
            waits: false,
        }
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> AsyncRead for Prompt<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.waits && Pin::new(&mut self.inner).poll_flush(cx)?.is_ready() {
            self.waits = false;
        }
        Pin::new(&mut self.inner).poll_read(cx, buffer)
    }
}

impl<S: AsyncWrite + Unpin> AsyncWrite for Prompt<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.waits = true;
        Pin::new(&mut self.inner).poll_write(cx, bytes)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let flushed = Pin::new(&mut self.inner).poll_flush(cx);
        if flushed.is_ready() {
            self.waits = false;
        }
        flushed
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt, BufWriter};

    use super::*;

    #[tokio::test]
    async fn a_question_leaves_before_its_answer_is_waited_for() {
        let (near, mut far) = tokio::io::duplex(64);
        let mut stream = Prompt::of(BufWriter::new(near));
        stream.write_all(b"question").await.expect("write");
        let answers = async {
            let mut asked = [0; 8];
            far.read_exact(&mut asked).await.expect("the question");
            far.write_all(b"answer").await.expect("write");
            asked
        };
        let mut answer = [0; 6];
        let (asked, read) = tokio::join!(answers, stream.read_exact(&mut answer));
        read.expect("the answer");
        assert_eq!((&asked, &answer), (b"question", b"answer"));
    }
}
