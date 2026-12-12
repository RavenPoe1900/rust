# Cabeceras de seguridad

> Lección [53 · Middlewares](../../loco/lecciones/53-middlewares.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Las **cabeceras de seguridad** son cabeceras HTTP que la respuesta envía para pedirle al navegador que active protecciones: `content-security-policy` (de dónde cargar scripts), `strict-transport-security` (usar siempre HTTPS), `x-frame-options` (no dejar meter la página en un iframe ajeno), `x-content-type-options: nosniff`... En Loco las añade el middleware `secure_headers` (con `enable: true`).

## Ejemplos

```http
X-Frame-Options: DENY
X-Content-Type-Options: nosniff
Strict-Transport-Security: max-age=31536000
```

## Para profundizar

Las cabeceras de seguridad son cabeceras de respuesta HTTP que activan protecciones en el navegador para mitigar clases de ataques del lado del cliente. Son una defensa en profundidad: no sustituyen al código seguro.

- **`Strict-Transport-Security`** (HSTS): obliga a usar HTTPS durante el periodo indicado, frente a ataques de *downgrade*.
- **`Content-Security-Policy`**: restringe los orígenes de scripts, estilos e imágenes. Es la mitigación más eficaz contra XSS.
- **`X-Frame-Options`** / `frame-ancestors` (de CSP): impiden que la página se incruste en un iframe ajeno (*clickjacking*).
- **`X-Content-Type-Options: nosniff`**: impide que el navegador deduzca el tipo MIME.
- **`Referrer-Policy`** y **`Permissions-Policy`**: controlan qué información se filtra y qué APIs del navegador puede usar la página.

- **En Loco**: el middleware `secure_headers` aplica un conjunto predefinido (basado en las recomendaciones de OWASP), configurable por entorno. Herramientas como securityheaders.com sirven para verificarlas.
