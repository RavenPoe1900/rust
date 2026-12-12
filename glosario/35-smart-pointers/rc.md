# Rc

> Lección [35 · Smart pointers](../../samples/35-smart-pointers/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`Rc<T>` (*Reference Counted*) permite que un valor tenga **varios dueños**. Guarda el valor en el heap junto a un **contador** de dueños:

```rust
let a = Rc::new(String::from("Luis"));
let b = Rc::clone(&a);           // otro dueño: el contador pasa a 2, no se copia el String
println!("{}", Rc::strong_count(&a));   // 2
```

Cada `Rc::clone` suma 1; cada dueño que muere resta 1; al llegar a 0 el valor se libera. Como la luz de una sala: el último en salir la apaga.

Límites: el valor es **solo de lectura** (para modificar: `Rc<RefCell<T>>`) y solo funciona en **un hilo** (para hilos: `Arc`).

## Ejemplos

```rust
use std::rc::Rc;

let config = Rc::new(String::from("modo oscuro"));
let a = Rc::clone(&config);   // mismo dato, contador = 2
let b = Rc::clone(&config);   // contador = 3
println!("{a} {b}");
```

## Para profundizar

`Rc<T>` (*Reference Counted*) proporciona **propiedad compartida** de un valor en el heap dentro de un único hilo. Mantiene un contador de referencias fuertes y otro de débiles; el valor se destruye cuando el contador fuerte llega a cero.

- **Clonado barato**: `Rc::clone` incrementa un contador (no atómico) y no copia el dato.
- **Solo lectura**: da acceso compartido (`&T`); para mutar se combina con `RefCell` o `Cell`.
- **No es `Send` ni `Sync`**: el contador no es atómico, así que el compilador impide enviarlo a otro hilo. Para eso existe `Arc`.
- **Ciclos**: dos `Rc` que se referencian mutuamente nunca llegan a cero y provocan una fuga. Se rompen con `Weak<T>`, típicamente en las referencias de hijo a padre.
- **Usos**: grafos, árboles con nodos compartidos y estado compartido en interfaces de un solo hilo.
