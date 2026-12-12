# Validación

> Lección [43 · Validación de peticiones](../../loco/lecciones/43-validacion.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Validar** es comprobar que los datos que llegan cumplen las **reglas del negocio** (un nombre de 2 a 60 letras, un precio no negativo, un email con forma de email) antes de usarlos. Es distinto de deserializar, que solo comprueba la forma (campos y tipos). En Loco se escriben las reglas con `#[validate(...)]` en el DTO, y el extractor `JsonValidateWithMessage` responde 400 con los errores por campo si algo falla.

## Ejemplos

```rust
use validator::Validate;

#[derive(Deserialize, Validate)]
pub struct CrearProducto {
    #[validate(length(min = 2, max = 100))]
    pub nombre: String,
    #[validate(range(min = 1))]
    pub precio: i32,
    #[validate(email)]
    pub contacto: String,
}

// en el handler:
params.validate()?;   // si falla → error con el detalle de cada campo
```

## Para profundizar

La validación verifica que los datos de entrada cumplen las reglas del dominio **antes** de procesarlos. Es una defensa en la frontera de confianza del sistema.

- **Niveles**: la forma y los tipos los garantiza la deserialización con serde (que daría un `400`/`422`); las reglas sobre los valores (longitud, rango, formato, email, URL, regex) el crate `validator` con `#[derive(Validate)]`; las reglas de negocio que dependen del estado (unicidad, existencia de relaciones) se validan en el servicio o modelo, y la base de datos con restricciones (`UNIQUE`, `CHECK`, `FK`) como última línea.
- **Respuesta**: `422 Unprocessable Content` con los errores por campo, para que el cliente pueda mostrarlos.
- **En Loco**: el extractor `JsonValidate<T>` deserializa y valida en un solo paso; también se puede llamar a `params.validate()?` de forma explícita.
- **Principio**: *parse, don't validate*. Convertir la entrada en tipos que garanticen la validez (`Email`, `Precio`) evita volver a validar en capas posteriores.
