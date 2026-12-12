# Préstamo (borrowing)

> Lección [17 · Referencias y borrowing](../../samples/17-borrowing/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Tomar prestado** (*borrowing*) es usar un valor a través de una referencia, sin quedarte con él. Permite que una función lea o modifique un valor sin que el llamador lo pierda.

La regla de oro: en cada momento puede haber **muchas referencias de lectura (`&`)** o **una sola de escritura (`&mut`)**, nunca las dos a la vez. Como un documento compartido: muchos pueden leerlo a la vez, pero si alguien lo está editando, nadie más debería tocarlo en ese momento.

## Ejemplos

```rust
let mut v = vec![1, 2, 3];
let a = &v;
let b = &v;              // ok: varias de lectura
println!("{a:?} {b:?}");

let c = &mut v;          // ok: a y b ya no se usan más
c.push(4);
```

## Para profundizar

Tomar prestado (*borrowing*) es crear una referencia a un valor sin transferir su propiedad. Las reglas, conocidas como *aliasing XOR mutability*, son:

1. En cualquier momento puede haber **o bien** cualquier número de referencias `&T`, **o bien** exactamente una `&mut T`.
2. Ninguna referencia puede sobrevivir al valor al que apunta.

- **Qué previene**: invalidación de iteradores, *use-after-free* y *data races*, todo ello al compilar.
- **Mientras dura el préstamo** el dueño también está restringido: con un `&mut` vivo, el dueño no puede ni leer el valor; con un `&` vivo, no puede modificarlo ni moverlo.
- **Reborrow**: pasar `&mut *x` (o simplemente `x` donde se espera `&mut T`) crea un préstamo más corto sin consumir la referencia original.
