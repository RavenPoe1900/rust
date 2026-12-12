# Variable

> Lección [09 · Variables, mut y const](../../samples/09-variables/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Una **variable** es un nombre que le pones a un valor para poder usarlo después. Es como una etiqueta pegada a una caja: la caja guarda el dato y la etiqueta te permite referirte a él.

Se crea con `let`: `let edad = 30;`. En Rust, por defecto, el valor de una variable **no se puede cambiar** después de crearla (para eso existe `mut`).

## Ejemplos

```rust
let edad = 30;
println!("{edad}"); // 30
```

## Para profundizar

Una variable es un enlace (*binding*) entre un nombre y un valor dentro de un ámbito, creado con `let`. Por defecto el enlace es inmutable, y el valor tiene un único dueño: la variable.

- **Declaración diferida**: `let x;` es válido si se asigna exactamente una vez antes de leerla; el compilador lo verifica (*definite initialization*).
- **Patrones**: el lado izquierdo de `let` es un patrón, así que puede desestructurar: `let (a, b) = par;`, `let Punto { x, y } = p;`.
- **Prefijo `_`**: `let _x` silencia el aviso de variable sin usar; `let _ = expr` descarta el valor inmediatamente (lo libera en ese momento).
