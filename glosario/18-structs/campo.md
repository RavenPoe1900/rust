# Campo

> Lección [18 · Structs y métodos](../../samples/18-structs/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **campo** es cada uno de los datos que forman un struct, con su nombre y su tipo (`nombre: String`). Se lee y se modifica con un punto: `usuario.nombre`.

- Para modificar un campo, la instancia entera tiene que ser `mut`.
- Por defecto los campos son **privados** fuera de su módulo (lección 22); `pub` los hace visibles.

## Ejemplos

```rust
let mut michi = Gato { nombre: String::from("Michi"), edad: 3 };
println!("{}", michi.nombre);
michi.edad += 1;
```

## Para profundizar

Un campo es un componente con nombre (o con posición, en las *tuple structs*) de un struct o de una variante de enum. Tiene su propio tipo y su propia visibilidad.

- **Privado por defecto**: un campo sin `pub` solo es accesible dentro del módulo que define el tipo. Esto permite mantener invariantes: el resto del código solo puede crear o modificar el valor a través de funciones del módulo.
- **Préstamos disjuntos**: el borrow checker permite tomar `&mut a.x` y `&mut a.y` a la vez, porque son campos distintos. Sin embargo, no lo permite a través de métodos `&mut self`, que prestan el struct entero.
- **Mover un campo**: se puede mover un campo fuera de un struct propio (move parcial), pero no fuera de uno prestado. Para eso existen `std::mem::take`, `replace` y `Option::take`.
