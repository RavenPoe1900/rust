# Mailer

> Lección [50 · Mailers](../../loco/lecciones/50-mailers.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **mailer** es el código de la aplicación que **prepara y envía un tipo de correo** (bienvenida, recuperar contraseña, aviso de stock). En Loco es un struct que implementa el trait `Mailer`, con un método por correo que llama a `mail_template` con las plantillas, el destinatario y los datos (`locals`). El envío pasa por la cola de workers y se hace por SMTP.

## Ejemplos

```rust
static BIENVENIDA: Dir<'_> = include_dir!("src/mailers/auth/welcome");

impl AuthMailer {
    pub async fn bienvenida(ctx: &AppContext, user: &users::Model) -> Result<()> {
        Self::mail_template(ctx, &BIENVENIDA, mailer::Args {
            to: user.email.clone(),
            locals: json!({ "nombre": user.name }),
            ..Default::default()
        }).await?;
        Ok(())
    }
}
```

## Para profundizar

Un mailer encapsula la composición y el envío de correos electrónicos de la aplicación: selecciona la plantilla, la rellena con datos y la entrega al transporte (SMTP o un proveedor como SES o Resend).

- **En Loco**: un struct que implementa `Mailer`, con métodos que llaman a `Self::mail_template(ctx, &DIR, mailer::Args { to, locals, .. })`. Las plantillas se incrustan en el binario con `include_dir!`.
- **Envío asíncrono**: el envío se encola como un job (`MailerWorker`), así que la petición no espera al servidor SMTP y los fallos transitorios se reintentan.
- **Multiparte**: cada email incluye versión HTML y de texto plano (`text.t`), por accesibilidad y para mejorar la entregabilidad.
- **Desarrollo y tests**: servidores SMTP de captura (mailpit, MailHog) en desarrollo; en tests, un *stub* que registra los envíos para verificarlos.
- **Entregabilidad en producción**: hay que configurar SPF, DKIM y DMARC en el dominio emisor, o los correos acabarán como spam.
