# Captura

> Lección [29 · Closures](../../samples/29-closures/README.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Capturar** es lo que hace una closure cuando usa una variable que no es parámetro suyo, sino que está a su alrededor:

```rust
let iva = 0.21;
let con_iva = |precio: f64| precio + precio * iva;   // captura iva
```

Una función `fn` normal no puede hacerlo (`error[E0434]: can't capture dynamic environment in a fn item`).

Por defecto la closure **toma prestada** la variable (para leerla o modificarla). Con `move` delante, **se la lleva**: la variable pasa a ser de la closure. Hace falta `move` cuando la closure va a vivir más que la variable, por ejemplo al devolverla o mandarla a otro hilo.

## Ejemplos

```rust
let mut cuenta = 0;
let mut incrementar = || cuenta += 1;   // préstamo mutable
incrementar();
incrementar();
println!("{cuenta}");                   // 2

let nombre = String::from("Ana");
let saludo = move || println!("Hola, {nombre}"); // nombre se mueve dentro
// println!("{nombre}"); → ERROR: valor movido
```

## Para profundizar

La captura es la forma en que una closure accede a las variables externas. El compilador elige el modo **menos restrictivo** que basta para el cuerpo: préstamo compartido (`&`), préstamo mutable (`&mut`) o por valor (move).

- **`move`**: fuerza la captura por valor de todo lo que usa la closure. Es necesario cuando la closure sobrevive al ámbito (hilos, tareas async, closures devueltas). Para tipos `Copy` implica una copia.
- **Capturas disjuntas** (edición 2021): se captura solo el campo usado (`self.x`) y no el struct entero, lo que reduce los conflictos con el borrow checker.
- **Patrón habitual**: clonar antes de mover (`let tx = tx.clone(); move || tx.send(..)`), o usar `Arc::clone` para compartir datos con varias tareas.
- **Préstamos activos**: mientras una closure que captura por `&mut` siga viva, la variable no puede usarse desde fuera.
