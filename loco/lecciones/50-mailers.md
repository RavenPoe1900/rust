# 50 · Mailers

> Código de la lección: [tienda/src/mailers/aviso_stock.rs](../tienda/src/mailers/aviso_stock.rs) · plantillas en [tienda/src/mailers/aviso_stock/stock_bajo/](../tienda/src/mailers/aviso_stock/stock_bajo/) · mailer de autenticación en [tienda/src/mailers/auth.rs](../tienda/src/mailers/auth.rs)
> Probar: necesitas un servidor de correo de pruebas en `localhost:1025` (sección 6) y después
> `curl -X POST localhost:5150/api/reportes/stock -H 'content-type: application/json' -d '{"umbral":5,"email":"jefe@tienda.com"}'`

<!-- nav -->
[← 49 · Tasks de CLI](49-tasks.md) · [Índice](../../README.md#hoja-de-ruta) · [51 · Storage y subida de archivos →](51-storage.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **mailer** y cómo envía correos una aplicación (**SMTP**);
- qué es una **plantilla** y cómo se escriben con **Tera**: variables `{{ }}` y bucles `{% for %}`;
- las tres plantillas de cada correo: **asunto**, **texto** y **HTML**;
- cómo se envía un correo desde el código con `mail_template` y `locals`;
- cómo es **por dentro** un correo real (MIME);
- cómo ver los correos en desarrollo y comprobarlos en los tests.

Usa lo visto en las lecciones [47](47-workers.md) (workers) y [34](../../samples/34-json/README.md) (`json!`).

---

## Conceptos desde cero

### 1. Enviar correos desde una aplicación

Una aplicación envía correos constantemente: bienvenida al registrarse, verificar el email, recuperar la contraseña, avisos ("stock bajo"). No los envía ella misma a cada buzón: se los entrega a un **servidor de correo** mediante el protocolo **SMTP** (*Simple Mail Transfer Protocol*), y ese servidor se encarga de hacerlos llegar.

**Analogía:** tú no llevas las cartas a cada casa; las dejas en la oficina de correos. SMTP es el idioma en que hablas con la oficina.

Un **mailer** es el código de tu aplicación que **prepara y envía** un tipo de correo. En Loco, cada mailer es un struct con un método por correo:

| Mailer | Correos |
|---|---|
| `AuthMailer` (generado con el proyecto) | `send_welcome`, `forgot_password`, `send_magic_link` |
| `AvisoStock` (esta lección) | `stock_bajo` |

### 2. Plantillas: el texto fijo con huecos

Casi todo el correo es igual siempre; solo cambian algunos datos (el nombre, la lista de productos). Una **plantilla** es un texto con **huecos** que se rellenan en el momento de enviar.

Loco usa **Tera**, un lenguaje de plantillas (parecido a Jinja de Python o Handlebars de JS). Tiene dos tipos de marcas:

| Marca | Para qué | Ejemplo | Resultado |
|---|---|---|---|
| **`{{ ... }}`** | **mostrar** un valor | `Hola {{ nombre }}` | `Hola Ana` |
| **`{% ... %}`** | **lógica**: bucles, condiciones | `{% for p in productos %}...{% endfor %}` | repite el bloque por cada elemento |

Más ejemplos:

```text
{{ total }}                                → 3
{{ nombre | upper }}                       → ANA        (un "filtro" transforma el valor)
{% if total > 1 %}productos{% else %}producto{% endif %}
{% for p in productos %}- {{ p }}
{% endfor %}
```

Los datos que rellenan los huecos se llaman **locals** (variables locales de la plantilla) y se pasan como JSON.

### 3. Un mailer: código + tres plantillas

Se genera con `cargo loco generate mailer aviso_stock`. Cada correo es una **carpeta con tres archivos**:

```text
src/mailers/aviso_stock/stock_bajo/
├── subject.t   ← el asunto
├── text.t      ← el cuerpo en texto plano
└── html.t      ← el cuerpo en HTML
```

**`subject.t`**:

```text
Stock bajo en {{ total }} producto(s)
```

**`text.t`**:

```text
Estos productos tienen poco stock:
{% for p in productos %}
- {{ p }}
{% endfor %}
```

**`html.t`**:

```html
<h1>Stock bajo</h1>
<ul>
{% for p in productos %}<li>{{ p }}</li>{% endfor %}
</ul>
```

¿Por qué texto **y** HTML? Los programas de correo modernos muestran el HTML; los antiguos, algunos lectores para personas ciegas y los filtros de spam usan el texto. Se envían los dos y el programa de correo elige.

El código, [`aviso_stock.rs`](../tienda/src/mailers/aviso_stock.rs):

```rust
static stock_bajo: Dir<'_> = include_dir!("src/mailers/aviso_stock/stock_bajo");

pub struct AvisoStock {}
impl Mailer for AvisoStock {}

impl AvisoStock {
    pub async fn stock_bajo(ctx: &AppContext, to: &str, productos: &[String]) -> Result<()> {
        Self::mail_template(
            ctx,
            &stock_bajo,                       // qué plantillas
            mailer::Args {
                to: to.to_string(),            // a quién
                locals: json!({                // con qué datos
                    "productos": productos,
                    "total": productos.len()
                }),
                ..Default::default()           // el resto (from, cc, bcc...) por defecto
            },
        )
        .await
    }
}
```

- **`include_dir!(...)`** mete la carpeta de plantillas **dentro del programa** al compilar (sección 7).
- **`impl Mailer for AvisoStock {}`** le da el método `mail_template` (el trait trae su implementación).
- **`locals: json!({...})`**: los datos para los huecos. `"productos"` es el `productos` del `{% for %}`; `"total"` el `{{ total }}`.
- `mailer::Args` también tiene `from` (remitente; por defecto `System <system@example.com>`), `reply_to`, `cc` y `bcc`.

Y se usa desde el worker de la lección 47:

```rust
AvisoStock::stock_bajo(&self.ctx, &args.email, &lista).await
```

### 4. Enviar no es instantáneo: pasa por los workers

`mail_template` **no envía** el correo en ese momento: rellena las plantillas y **encola** el envío como un trabajo (con un worker interno de Loco, `MailerWorker`). Así quien pide el correo no espera al servidor SMTP. Todo lo de la lección 47 se aplica: en desarrollo (`BackgroundAsync`) se envía enseguida en segundo plano; si el envío falla, el error queda en el log:

```text
ERROR loco_rs::mailer: mailer error err="Error sending email (smtp): 'Connection error: Connection refused (os error 111)'"
```

Ese error es el que aparece si no hay ningún servidor de correo escuchando (sección 6).

### 5. Cómo es un correo de verdad

Este es el correo **real** que envió la aplicación, capturado con un servidor SMTP de prueba:

```text
From: System <system@example.com>
To: jefe@tienda.com
Subject: Stock bajo en 3 =?utf-8?b?cHJvZHVjdG8ocykK?=
MIME-Version: 1.0
Date: Fri, 11 Dec 2026 17:36:51 +0000
Content-Type: multipart/alternative;
 boundary="6nNVPsM51J60FygbTODsriU7cSREaYyFG6xtXxh5"

--6nNVPsM51J60FygbTODsriU7cSREaYyFG6xtXxh5
Content-Type: text/plain; charset=utf-8
Content-Transfer-Encoding: quoted-printable

Estos productos tienen poco stock:

- Mouse inal=C3=A1mbrico (stock: 2)

- Monitor 27" (stock: 0)

- Webcam (stock: 4)


--6nNVPsM51J60FygbTODsriU7cSREaYyFG6xtXxh5
Content-Type: text/html; charset=utf-8
Content-Transfer-Encoding: quoted-printable

<h1>Stock bajo</h1>
<ul>
<li>Mouse inal=C3=A1mbrico (stock: 2)</li><li>Monitor 27" (stock: 0)</li><l=
i>Webcam (stock: 4)</li>
</ul>

--6nNVPsM51J60FygbTODsriU7cSREaYyFG6xtXxh5--
```

Este formato se llama **MIME**. Lo que se ve:

- **Cabeceras** arriba (`From`, `To`, `Subject`, `Date`), y después el cuerpo.
- **`multipart/alternative`**: el correo lleva **dos versiones** del mismo contenido (texto y HTML), separadas por la línea `--6nNVPs...` (el *boundary*).
- **`=C3=A1`** es la `á` de "inalámbrico". El correo se diseñó para texto ASCII; los caracteres especiales se codifican (*quoted-printable*). Tu programa de correo lo descodifica y muestra "inalámbrico".
- **`=?utf-8?b?cHJvZHVjdG8ocykK?=`** en el asunto es `producto(s)` más un salto de línea, codificado en base64. El salto de línea viene del final del archivo `subject.t`.
- `=` al final de una línea del HTML (`<l=`) indica "esta línea continúa": las líneas largas se cortan.
- Las líneas en blanco entre productos vienen de los saltos de línea alrededor de `{% for %}` y `{% endfor %}` en `text.t`. En Tera se pueden eliminar con `{%-` y `-%}`.

**Consecuencia para los tests:** si buscas `"inalámbrico"` en el correo crudo, no lo encontrarás. Por eso el test de la lección 46 busca fragmentos ASCII: `correo.contains("Mouse inal")`.

### 6. Ver los correos en desarrollo

En [`config/development.yaml`](../tienda/config/development.yaml), el mailer apunta a un servidor SMTP **local**:

```yaml
mailer:
  smtp:
    enable: true
    host: <%= get_env(name="MAILER_HOST", default="localhost") %>
    port: 1025
    secure: false
```

En desarrollo no quieres enviar correos de verdad. Lo habitual es arrancar un **servidor de correo de pruebas** como [mailpit](https://github.com/axllent/mailpit): escucha en el puerto 1025, **atrapa** todos los correos sin enviarlos y los muestra en una página web (`http://localhost:8025`).

```bash
mailpit            # o con Docker: docker run -p 1025:1025 -p 8025:8025 axllent/mailpit
```

Sin él, verás el `Connection refused` de la sección 4.

En producción se cambia `host`, `port`, `secure: true` y las credenciales (`auth`) por los de un proveedor real (el de tu dominio, Amazon SES, Postmark...), con variables de entorno.

### 7. En los tests: los correos no se envían

En `config/test.yaml` está `mailer.stub: true`: los correos **se guardan en memoria** en vez de enviarse. El test de la lección 46 los comprueba:

```rust
let entregas = boot.app_context.mailer.as_ref().unwrap().deliveries();
assert_eq!(entregas.count, 1);
let correo = &entregas.messages[0];          // el correo MIME completo, como texto
assert!(correo.contains("Subject: Stock bajo en 2"));
assert!(correo.contains("Mouse inal"));
assert!(!correo.contains("Teclado"));
```

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Leer las tres plantillas de [stock_bajo/](../tienda/src/mailers/aviso_stock/stock_bajo/) y cambiar el asunto | Tera: `{{ }}` y `{% for %}` (secciones 2 y 3) |
| 🟡 Intermedio | Leer [aviso_stock.rs](../tienda/src/mailers/aviso_stock.rs); arrancar mailpit y lanzar el `curl` | `mail_template`, `locals` y el correo en el navegador (secciones 3 y 6) |
| 🔴 Avanzado | Leer [auth.rs](../tienda/src/mailers/auth.rs) y [tests/workers/reporte_stock.rs](../tienda/tests/workers/reporte_stock.rs) | Los correos de autenticación y cómo se prueban (secciones 5 y 7) |

**Del código, lo que no se ha explicado arriba:**
- `#![allow(non_upper_case_globals)]`: Rust espera que las `static` se escriban en MAYÚSCULAS; el generador usa el nombre del correo en minúsculas (`stock_bajo`), y esta línea desactiva ese aviso.
- `static stock_bajo: Dir<'_>`: una variable global de solo lectura (`static`) con la carpeta incluida en el binario. `'_` es un lifetime (lección 28) que el compilador deduce.
- La plantilla de bienvenida usa `{{host}}`: `send_welcome` pasa en `locals` la URL del servidor (`"host": ctx.config.server.full_url()`) para construir el enlace de verificación.

## Si vienes de NestJS

| NestJS | Loco |
|---|---|
| `@nestjs-modules/mailer` + `nodemailer` | `impl Mailer` + `mail_template`, incluido |
| plantillas Handlebars / Pug | plantillas Tera (`subject.t`, `text.t`, `html.t`) |
| `mailerService.sendMail({ to, template, context })` | `Self::mail_template(ctx, &dir, Args { to, locals, .. })` |
| `context: {...}` | `locals: json!({...})` |
| encolar con BullMQ a mano | ya pasa por la cola de workers |
| Ethereal / Mailtrap para pruebas | mailpit en `localhost:1025` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `Connection refused (os error 111)` en el log | No hay servidor SMTP en `localhost:1025` | Arrancar mailpit |
| Un hueco sale vacío o da error al renderizar | El nombre en la plantilla no coincide con el de `locals` | Usar el mismo nombre en `json!` y en `{{ }}` |
| Cambié una plantilla y no se nota | Están dentro del binario (`include_dir!`) | Recompilar (`cargo loco start` lo hace) |
| El test no encuentra un texto con acentos | El correo crudo está codificado (`=C3=A1`) | Buscar fragmentos ASCII |
| El asunto tiene un salto de línea raro | `subject.t` termina en salto de línea | Quitarlo o usar `{%-`/`-%}` |
| El cliente recibe 202 pero el correo no llega | El envío falló en segundo plano | Mirar el log del servidor |

## Cómo funciona por dentro

**`include_dir!` mete los archivos en el ejecutable.** Es una macro que, al compilar, lee la carpeta y la convierte en datos dentro del binario. El programa final no necesita la carpeta `src/mailers/...` para funcionar: se despliega un solo archivo. La contrapartida: cambiar una plantilla exige recompilar.

**Renderizar y encolar.** `mail_template` busca `subject.t`, `text.t` y `html.t` en el `Dir`, los rellena con Tera y los `locals`, construye un `Email` y lo encola con `MailerWorker::perform_later`. El worker lo envía por SMTP con la configuración de `mailer.smtp` (o lo guarda en memoria si `stub: true`).

**SMTP, a grandes rasgos.** El programa se conecta al servidor de correo y conversa con comandos de texto: `EHLO` (saludo), `MAIL FROM` (remitente), `RCPT TO` (destinatario), `DATA` (y a continuación el correo MIME completo, terminado en una línea con un punto) y `QUIT`.

## Resumen

- Un **mailer** prepara y envía un tipo de correo; lo entrega a un servidor de correo por **SMTP**.
- Cada correo son **tres plantillas Tera**: `subject.t`, `text.t`, `html.t`. `{{ x }}` muestra un valor; `{% for %}` / `{% if %}` son lógica.
- Se envía con **`Self::mail_template(ctx, &dir, mailer::Args { to, locals: json!({...}), .. })`**.
- El envío **pasa por la cola de workers**: no bloquea, y los fallos quedan en el log.
- Un correo real es **MIME**: texto y HTML juntos, con los caracteres especiales codificados.
- En desarrollo, usa **mailpit** en el puerto 1025; en tests, `stub: true` y `deliveries()`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Mailer](../../glosario/50-mailers/mailer.md) · [Plantilla](../../glosario/50-mailers/plantilla.md) · [Tera](../../glosario/50-mailers/tera.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 49 · Tasks de CLI](49-tasks.md) · [Índice](../../README.md#hoja-de-ruta) · [51 · Storage y subida de archivos →](51-storage.md)
<!-- /nav -->
