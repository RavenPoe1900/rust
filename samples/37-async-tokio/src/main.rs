//! Lección 37 · Async con tokio
//! Async Book: https://rust-lang.github.io/async-book/
//!
//! - `async fn` devuelve un Future: NO hace nada hasta que alguien lo `.await`.
//! - Rust no trae runtime async; tokio es el estándar de facto (lo usan axum y Loco).
//! - Async es para esperar I/O (red, disco, BD) sin bloquear hilos. Para cálculo
//!   pesado usa hilos (lección 36) o `tokio::task::spawn_blocking`.

use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, mpsc};
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
async fn buscar_usuario(id: u32) -> String {
    sleep(Duration::from_millis(50)).await; // simula una consulta (NO bloquea el hilo)
    format!("usuario#{id}")
}

async fn basico() {
    let futuro = buscar_usuario(1); // todavía no se ejecutó nada
    let u = futuro.await; // ahora sí
    println!("  {u}");
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Secuencial vs concurrente. `join!` ≈ Promise.all; `spawn` ≈ lanzar en segundo plano.
async fn intermedio() {
    let t = Instant::now();
    let a = buscar_usuario(1).await;
    let b = buscar_usuario(2).await;
    println!("  secuencial: {a}, {b} en {:?}", t.elapsed()); // ~100ms

    let t = Instant::now();
    let (a, b) = tokio::join!(buscar_usuario(1), buscar_usuario(2));
    println!("  join!:      {a}, {b} en {:?}", t.elapsed()); // ~50ms

    // spawn: tarea independiente (puede correr en otro hilo del runtime).
    let handle = tokio::spawn(async { buscar_usuario(3).await });
    println!("  spawn → {}", handle.await.unwrap());

    // JoinSet: muchas tareas, resultados en orden de finalización.
    let mut set = JoinSet::new();
    for id in 10..15 {
        set.spawn(buscar_usuario(id));
    }
    let mut todos = set.join_all().await;
    todos.sort();
    println!("  JoinSet: {todos:?}");
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Timeouts, select!, canales async y estado compartido.
async fn lento() -> &'static str {
    sleep(Duration::from_secs(5)).await;
    "lento"
}

async fn con_timeout() -> Result<&'static str, &'static str> {
    timeout(Duration::from_millis(20), lento()).await.map_err(|_| "timeout")
}

async fn el_mas_rapido() -> &'static str {
    // select!: espera al PRIMERO que termine y CANCELA el resto (≈ Promise.race).
    tokio::select! {
        r = lento() => r,
        _ = sleep(Duration::from_millis(10)) => "rápido",
    }
}

// Productor/consumidor con canal async con capacidad (backpressure).
async fn pipeline(n: u32) -> u32 {
    let (tx, mut rx) = mpsc::channel::<u32>(8);
    tokio::spawn(async move {
        for i in 1..=n {
            tx.send(i).await.unwrap(); // espera si el canal está lleno
        }
    }); // al terminar, `tx` se libera y el canal se cierra
    let mut suma = 0;
    while let Some(v) = rx.recv().await {
        suma += v;
    }
    suma
}

// tokio::sync::Mutex: su lock se puede mantener a través de un `.await`
// (el de std NO debe cruzar un await).
async fn contador_compartido(tareas: u32) -> u32 {
    let contador = Arc::new(Mutex::new(0));
    let mut set = JoinSet::new();
    for _ in 0..tareas {
        let c = Arc::clone(&contador);
        set.spawn(async move {
            let mut guard = c.lock().await;
            sleep(Duration::from_millis(1)).await; // ✅ seguro con el Mutex de tokio
            *guard += 1;
        });
    }
    set.join_all().await;
    *contador.lock().await
}

async fn avanzado() {
    println!("  timeout:  {:?}", con_timeout().await);
    println!("  select!:  {}", el_mas_rapido().await);
    println!("  pipeline: {}", pipeline(100).await);
    println!("  contador: {}", contador_compartido(20).await);
}

// `#[tokio::main]` crea el runtime y ejecuta main como async.
#[tokio::main]
async fn main() {
    println!("── básico ──");
    basico().await;
    println!("── intermedio ──");
    intermedio().await;
    println!("── avanzado ──");
    avanzado().await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test] // como #[test], pero con runtime tokio
    async fn concurrente_es_mas_rapido() {
        let t = Instant::now();
        let _ = tokio::join!(buscar_usuario(1), buscar_usuario(2), buscar_usuario(3));
        assert!(t.elapsed() < Duration::from_millis(140));
    }

    #[tokio::test]
    async fn timeout_y_select() {
        assert_eq!(con_timeout().await, Err("timeout"));
        assert_eq!(el_mas_rapido().await, "rápido");
    }

    #[tokio::test]
    async fn canal_y_mutex() {
        assert_eq!(pipeline(10).await, 55);
        assert_eq!(contador_compartido(10).await, 10);
    }
}
