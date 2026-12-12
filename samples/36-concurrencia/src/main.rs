//! Lección 36 · Concurrencia: threads, canales, Arc, Mutex
//! Rust Book: capítulo 16
//!
//! "Fearless concurrency": los errores típicos (data races) son errores de
//! COMPILACIÓN, gracias a los traits `Send` (se puede mover a otro hilo) y
//! `Sync` (se puede compartir entre hilos).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
fn basico() {
    // spawn lanza un hilo del sistema operativo; devuelve un JoinHandle.
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("  hilo: {i}");
            thread::sleep(Duration::from_millis(1));
        }
        "resultado del hilo" // el hilo puede devolver un valor
    });
    println!("  main sigue trabajando...");
    let r = handle.join().unwrap(); // esperar a que termine
    println!("  join → {r}");

    // `move`: el hilo se lleva la propiedad (puede vivir más que la función).
    let datos = vec![1, 2, 3];
    let h = thread::spawn(move || datos.iter().sum::<i32>());
    // println!("{datos:?}");   // ❌ `datos` se movió al hilo
    println!("  suma en otro hilo: {}", h.join().unwrap());
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Canales (mpsc = multiple producer, single consumer): "comparte memoria comunicando".
fn procesar_en_paralelo(trabajos: Vec<u64>) -> Vec<u64> {
    let (tx, rx) = mpsc::channel();
    for n in trabajos {
        let tx = tx.clone(); // un emisor por hilo
        thread::spawn(move || {
            tx.send(n * n).unwrap();
        });
    }
    drop(tx); // cerrar el emisor original: si no, `rx` esperaría para siempre
    let mut resultados: Vec<u64> = rx.iter().collect(); // termina cuando no quedan emisores
    resultados.sort();
    resultados
}

fn intermedio() {
    println!("  cuadrados: {:?}", procesar_en_paralelo(vec![1, 2, 3, 4]));
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Memoria compartida: Arc (Rc para hilos) + Mutex / RwLock / atómicos; thread::scope.
fn contador_con_mutex(hilos: usize, incrementos: usize) -> usize {
    let contador = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..hilos {
        let c = Arc::clone(&contador);
        handles.push(thread::spawn(move || {
            for _ in 0..incrementos {
                *c.lock().unwrap() += 1; // el lock se libera al final de la sentencia
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    *contador.lock().unwrap()
}

fn contador_atomico(hilos: usize, incrementos: usize) -> usize {
    // Para contadores simples, un atómico es más rápido que un Mutex.
    let contador = AtomicUsize::new(0);
    // thread::scope: los hilos pueden PRESTAR variables locales (sin Arc),
    // porque el scope garantiza que terminan antes de salir.
    thread::scope(|s| {
        for _ in 0..hilos {
            s.spawn(|| {
                for _ in 0..incrementos {
                    contador.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    contador.load(Ordering::Relaxed)
}

fn suma_por_partes(datos: &[u64], partes: usize) -> u64 {
    let tam = datos.len().div_ceil(partes).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = datos.chunks(tam).map(|trozo| s.spawn(move || trozo.iter().sum::<u64>())).collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

fn avanzado() {
    println!("  mutex:   {}", contador_con_mutex(8, 1000));
    println!("  atómico: {}", contador_atomico(8, 1000));
    let datos: Vec<u64> = (1..=1_000_000).collect();
    println!("  suma en 4 hilos: {}", suma_por_partes(&datos, 4));

    // RwLock: muchos lectores O un escritor (bueno para configs que se leen mucho).
    let config = Arc::new(RwLock::new(String::from("v1")));
    {
        let lector1 = config.read().unwrap();
        let lector2 = config.read().unwrap(); // ✅ lecturas simultáneas
        println!("  config: {lector1} {lector2}");
    }
    *config.write().unwrap() = "v2".into();
    println!("  config actualizada: {}", config.read().unwrap());

    // ❌ Esto no compila: Rc no es `Send`, no se puede enviar a otro hilo.
    // let rc = std::rc::Rc::new(1);
    // thread::spawn(move || println!("{rc}"));
}

fn main() {
    println!("── básico ──");
    basico();
    println!("── intermedio ──");
    intermedio();
    println!("── avanzado ──");
    avanzado();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canales() {
        assert_eq!(procesar_en_paralelo(vec![3, 1, 2]), vec![1, 4, 9]);
        assert!(procesar_en_paralelo(vec![]).is_empty());
    }

    #[test]
    fn sin_data_races() {
        assert_eq!(contador_con_mutex(10, 500), 5000);
        assert_eq!(contador_atomico(10, 500), 5000);
    }

    #[test]
    fn scope_presta_datos() {
        let datos: Vec<u64> = (1..=100).collect();
        assert_eq!(suma_por_partes(&datos, 3), 5050);
        assert_eq!(suma_por_partes(&[], 3), 0);
    }
}
