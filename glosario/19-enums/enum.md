# Enum

> Lección [19 · Enums, Option y match](../../samples/19-enums/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **enum** (de *enumeration*) es un tipo que solo puede tomar **uno de una lista fija de valores**. Cada valor posible se llama **variante**.

```rust
enum EstadoPedido { Pendiente, Enviado, Entregado, Cancelado }
let e = EstadoPedido::Enviado;
```

A diferencia de un texto, no se puede escribir un estado que no exista. Y a diferencia de los enums de otros lenguajes, en Rust **cada variante puede llevar sus propios datos**: `Pago::Tarjeta { ultimos4: String::from("4242") }`. Un struct tiene todos sus campos a la vez; un enum es solo una de sus variantes.

## Ejemplos

```rust
enum Estado {
    Activo,
    Suspendido { dias: u32 },
    Bloqueado(String),          // motivo
}

let e = Estado::Bloqueado("spam".into());
```

## Para profundizar

Un `enum` es un **tipo suma** (*tagged union*): un valor es exactamente una de varias variantes, y cada variante puede llevar sus propios datos. Junto con los structs (tipos producto), forman los tipos de datos algebraicos de Rust.

- **Representación**: un discriminante (la etiqueta) más espacio para la variante más grande. El compilador aprovecha valores imposibles (*niche optimization*), de modo que `Option<&T>` o `Option<Box<T>>` ocupan lo mismo que un puntero.
- **Modelado**: permite que los estados inválidos sean irrepresentables. En lugar de un struct con campos opcionales que dependen de una bandera, cada estado tiene exactamente los datos que necesita.
- **Comportamiento**: los enums admiten bloques `impl` y traits como cualquier otro tipo.
- **`#[non_exhaustive]`**: en librerías, obliga a los usuarios a incluir un brazo `_`, para poder añadir variantes sin romper la compatibilidad.
