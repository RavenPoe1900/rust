# RefCell

> Lección [35 · Smart pointers](../../samples/35-smart-pointers/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

`RefCell<T>` permite **modificar un valor aunque solo tengas un préstamo compartido** de él. Sigue las mismas reglas de préstamo de siempre (muchos lectores o un escritor), pero las comprueba **mientras el programa corre**, no al compilar:

```rust
let contador = RefCell::new(0);     // sin mut
*contador.borrow_mut() += 1;        // préstamo para escribir
println!("{}", contador.borrow());  // préstamo para leer
```

Si rompes la regla (dos `borrow_mut()` a la vez), hay un **panic**: `RefCell already borrowed`.

Se combina con `Rc` (`Rc<RefCell<T>>`) para tener varios dueños que pueden modificar. Solo funciona en un hilo; entre hilos se usa `Mutex`.

## Ejemplos

```rust
use std::cell::RefCell;

let lista = RefCell::new(vec![1, 2]);
lista.borrow_mut().push(3);           // modificar con solo `&lista`
println!("{:?}", lista.borrow());     // [1, 2, 3]

let _a = lista.borrow_mut();
let _b = lista.borrow_mut();          // panic: already borrowed
```

## Para profundizar

`RefCell<T>` proporciona **mutabilidad interior** con préstamos verificados en ejecución. `borrow()` devuelve un guard `Ref<T>` y `borrow_mut()` un `RefMut<T>`, y lleva la cuenta de los préstamos activos para aplicar la regla "muchos lectores o un escritor".

- **Fallo**: si se viola la regla, se produce un panic (`BorrowMutError`). Las variantes `try_borrow` y `try_borrow_mut` devuelven `Result`.
- **Solo un hilo**: es `Send` pero no `Sync`. El equivalente entre hilos es `Mutex` o `RwLock`.
- **Coste**: un contador y una comprobación por préstamo.
- **Usos**: estructuras compartidas con `Rc<RefCell<T>>`, *mocks* en tests que registran llamadas a través de `&self`, y cachés internas.
- **Riesgo**: mantener un `RefMut` vivo más de lo necesario (por ejemplo, durante un bucle que vuelve a pedir el préstamo) provoca panics difíciles de prever. Conviene acotar los guards con bloques.
