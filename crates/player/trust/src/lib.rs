//! Knows a device at home again, such as a UniFi console or a Hue bridge. It signs its own
//! certificate, so nobody vouches for it. The one that is seen when the person connects is
//! remembered, and from then on no other one gets the key.
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, Error, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, aws_lc_rs, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Debug, Default)]
struct Seen {
    /// The fingerprint of the certificate that counts. None until the first one.
    print: Option<String>,
    /// Another one was shown.
    other: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Trust(Arc<Mutex<Seen>>);

impl Trust {
    /// Only the device with this fingerprint counts.
    pub fn only(print: String) -> Self {
        let trust = Self::default();
        trust.seen(|s| s.print = Some(print));
        trust
    }

    fn seen<T>(&self, f: impl FnOnce(&mut Seen) -> T) -> T {
        f(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn print(&self) -> Option<String> {
        self.seen(|s| s.print.clone())
    }

    /// Whether somebody else answered at the address.
    pub fn broken(&self) -> bool {
        self.seen(|s| s.other)
    }

    fn accepts(&self, certificate: &[u8]) -> bool {
        let digest = Sha256::digest(certificate);
        let print: String = digest.iter().fold(String::new(), |mut all, b| {
            let _ = write!(all, "{b:02x}");
            all
        });
        self.seen(|s| {
            let known = s.print.get_or_insert_with(|| print.clone());
            s.other = *known != print;
            !s.other
        })
    }

    pub fn config(&self) -> Option<ClientConfig> {
        let provider = Arc::new(aws_lc_rs::default_provider());
        let only = Only {
            trust: self.clone(),
            provider: provider.clone(),
        };
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .ok()?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(only))
            .with_no_client_auth();
        Some(config)
    }
}

#[derive(Debug)]
struct Only {
    trust: Trust,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for Only {
    fn verify_server_cert(
        &self,
        certificate: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        if self.trust.accepts(certificate) {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(CertificateError::ApplicationVerificationFailure.into())
        }
    }

    // These prove that whoever answers also has the key of the certificate.
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let known = &self.provider.signature_verification_algorithms;
        verify_tls12_signature(message, cert, signed, known)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        let known = &self.provider.signature_verification_algorithms;
        verify_tls13_signature(message, cert, signed, known)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_first_certificate_counts() {
        let trust = Trust::default();
        assert!(trust.accepts(b"one") && trust.accepts(b"one") && !trust.broken());
        let print = trust.print().unwrap();
        // The next start knows it too.
        let trust = Trust::only(print);
        assert!(!trust.accepts(b"two") && trust.broken());
        assert!(trust.accepts(b"one") && !trust.broken());
        assert!(trust.config().is_some());
    }
}
