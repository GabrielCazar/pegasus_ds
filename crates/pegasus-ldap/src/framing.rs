//! Delimitação BER para transportes LDAP autenticados.

use std::io::{self, Read};

use crate::{DecodeError, MAX_FRAME_LEN, frame_len};

/// Falha ao receber um quadro de um fluxo.
#[derive(Debug)]
pub enum FrameError {
    /// Falha do transporte, incluindo EOF no meio do quadro.
    Io(io::Error),
    /// Envelope rejeitado antes de ler o corpo.
    Envelope(DecodeError),
}

/// Lê um quadro inteiro usando um buffer fornecido pelo chamador.
/// Retorna `None` para EOF entre quadros. O transporte deve impor um prazo
/// para o quadro inteiro e encerrar a sessão quando esta função falhar.
/// Se o buffer puder conter credenciais, o chamador deve limitar sua vida útil.
///
/// # Errors
///
/// Retorna erro por falha de leitura, truncamento ou envelope inválido.
pub fn read_frame<'a>(
    reader: &mut impl Read,
    buffer: &'a mut [u8; MAX_FRAME_LEN],
) -> Result<Option<&'a [u8]>, FrameError> {
    match reader.read_exact(&mut buffer[..1]) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(error) => return Err(FrameError::Io(error)),
    }

    let mut received = 1;
    let length = loop {
        match frame_len(&buffer[..received]) {
            Ok(length) => break length,
            Err(DecodeError::Incomplete) => {
                reader
                    .read_exact(&mut buffer[received..=received])
                    .map_err(FrameError::Io)?;
                received += 1;
            }
            Err(error) => return Err(FrameError::Envelope(error)),
        }
    };
    reader
        .read_exact(&mut buffer[received..length])
        .map_err(FrameError::Io)?;
    Ok(Some(&buffer[..length]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNBIND: &[u8] = b"\x30\x05\x02\x01\x01\x42\x00";

    #[test]
    fn reads_consecutive_frames_without_consuming_the_next() {
        let frames = [UNBIND, UNBIND].concat();
        let mut input = frames.as_slice();
        let mut buffer = [0; MAX_FRAME_LEN];
        for _ in 0..2 {
            assert_eq!(read_frame(&mut input, &mut buffer).unwrap(), Some(UNBIND));
        }
        assert_eq!(read_frame(&mut input, &mut buffer).unwrap(), None);
    }

    #[test]
    fn rejects_truncation_and_oversized_envelope() {
        let mut buffer = [0; MAX_FRAME_LEN];
        for end in 1..UNBIND.len() {
            assert!(matches!(
                read_frame(&mut &UNBIND[..end], &mut buffer),
                Err(FrameError::Io(error)) if error.kind() == io::ErrorKind::UnexpectedEof
            ));
        }
        let mut input = &b"\x30\x82\x40\x00sentinel"[..];
        assert!(matches!(
            read_frame(&mut input, &mut buffer),
            Err(FrameError::Envelope(DecodeError::LimitExceeded))
        ));
        assert_eq!(input, b"sentinel");
    }
}
