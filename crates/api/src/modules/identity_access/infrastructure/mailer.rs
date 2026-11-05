use std::sync::Mutex;

use async_trait::async_trait;
use lettre::message::Mailbox;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use shared_kernel::vo::Email;
use shared_kernel::Result;

use crate::modules::identity_access::domain::ports::MailerPort;

pub struct LogMailer;

#[async_trait]
impl MailerPort for LogMailer {
    async fn send_password_reset(&self, to: &Email, _reset_link: &str) -> Result<()> {
        tracing::warn!(
            to = %to,
            "MAILER não configurado: e-mail de recuperação não enviado (link omitido do log)"
        );
        Result::ok(())
    }
}

#[derive(Default)]
pub struct FakeMailer {
    pub sent: Mutex<Vec<(String, String)>>,
}

impl FakeMailer {
    pub fn sent(&self) -> Vec<(String, String)> {
        self.sent.lock().unwrap().clone()
    }
}

#[async_trait]
impl MailerPort for FakeMailer {
    async fn send_password_reset(&self, to: &Email, reset_link: &str) -> Result<()> {
        self.sent
            .lock()
            .unwrap()
            .push((to.value().to_string(), reset_link.to_string()));
        Result::ok(())
    }
}

pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
}

impl SmtpMailer {
    pub fn from_env() -> anyhow::Result<Option<Self>> {
        let host = std::env::var("MAILER_HOST").unwrap_or_default();
        if host.trim().is_empty() {
            return Ok(None);
        }

        let port: u16 = std::env::var("MAILER_PORT")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(587);
        let tls = std::env::var("MAILER_TLS")
            .map(|value| value != "false" && value != "0")
            .unwrap_or(true);

        let mut builder = if tls {
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&host)?
        } else {
            AsyncSmtpTransport::<Tokio1Executor>::relay(&host)?
        };
        builder = builder.port(port);

        let user = std::env::var("MAILER_USER")
            .ok()
            .filter(|value| !value.is_empty());
        let password = std::env::var("MAILER_PASSWORD")
            .ok()
            .filter(|value| !value.is_empty());
        if let (Some(user), Some(password)) = (user, password) {
            builder = builder.credentials(Credentials::new(user, password));
        }

        let from_raw =
            std::env::var("MAILER_FROM").unwrap_or_else(|_| "no-reply@eskcti.com.br".into());
        let from_address = from_raw
            .parse::<lettre::Address>()
            .map_err(|error| anyhow::anyhow!("MAILER_FROM inválido: {error}"))?;

        Ok(Some(Self {
            transport: builder.build(),
            from: Mailbox::new(None, from_address),
        }))
    }
}

#[async_trait]
impl MailerPort for SmtpMailer {
    async fn send_password_reset(&self, to: &Email, reset_link: &str) -> Result<()> {
        let address = match to.value().parse::<lettre::Address>() {
            Ok(address) => address,
            Err(_) => return Result::err("endereço de e-mail inválido"),
        };

        let message = match Message::builder()
            .from(self.from.clone())
            .to(Mailbox::new(None, address))
            .subject("Recuperação de senha - Portfólio EskCti")
            .body(format!("Use o link para redefinir sua senha: {reset_link}"))
        {
            Ok(message) => message,
            Err(error) => {
                tracing::error!("falha ao montar e-mail: {error}");
                return Result::err("falha ao enviar e-mail");
            }
        };

        match self.transport.send(message).await {
            Ok(_) => Result::ok(()),
            Err(error) => {
                tracing::error!("falha ao enviar e-mail: {error}");
                Result::err("falha ao enviar e-mail")
            }
        }
    }
}
