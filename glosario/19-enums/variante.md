# Variante

> Lección [19 · Enums, Option y match](../../samples/19-enums/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **variante** es cada una de las opciones posibles de un enum. Se escribe `Tipo::Variante`: `EstadoPedido::Enviado`.

Puede ser de tres formas:
- **sin datos**: `Efectivo`;
- **con campos con nombre**, como un struct: `Tarjeta { ultimos4: String }`;
- **con datos por posición**, como una tupla: `Transferencia(String)`.

Los datos se sacan con `match` o `if let`: `Pago::Tarjeta { ultimos4 } => ...`.

## Ejemplos

```rust
let a = Estado::Activo;
let s = Estado::Suspendido { dias: 7 };

if let Estado::Suspendido { dias } = s {
    println!("suspendido {dias} días");
}
```

## Para profundizar

Una variante es cada uno de los constructores posibles de un enum. Tiene tres formas: **unitaria** (`Activo`), **tupla** (`Bloqueado(String)`) y **struct** (`Suspendido { dias: u32 }`).

- **Espacio de nombres**: se accede con `Enum::Variante`; un `use Enum::*` las trae al ámbito (como hace el *prelude* con `Some`, `None`, `Ok`, `Err`).
- **Las variantes tupla son funciones**: `Bloqueado` tiene tipo `fn(String) -> Estado`, así que se puede pasar directamente: `motivos.into_iter().map(Estado::Bloqueado)`.
- **Las variantes no son tipos**: no se puede declarar un parámetro de tipo `Estado::Activo`. Si una variante necesita su propia lógica, sus datos se extraen a un struct: `Bloqueado(InfoBloqueo)`.
- **Discriminantes explícitos**: en enums sin datos se pueden fijar (`Rojo = 1`) y convertir con `as i32`.
