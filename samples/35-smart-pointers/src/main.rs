//! Lección 35 · Smart pointers: Box, Rc, RefCell, Weak
//! Rust Book: capítulo 15
//!
//! | Tipo          | Para qué                                             |
//! |---------------|------------------------------------------------------|
//! | `Box<T>`      | un dueño, dato en el heap (tipos recursivos, dyn)    |
//! | `Rc<T>`       | VARIOS dueños (solo lectura, un hilo)                |
//! | `RefCell<T>`  | mutar a través de `&` (reglas de préstamo en runtime)|
//! | `Weak<T>`     | referencia que no mantiene vivo el valor (evita ciclos)|
//! | `Arc<T>`      | como Rc pero entre hilos → lección 36                |

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::{Rc, Weak};

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Box: un tipo recursivo necesita tamaño conocido. `Box` es un puntero (tamaño fijo).
#[derive(Debug)]
enum Lista {
    Nodo(i32, Box<Lista>),
    Fin,
}

use Lista::{Fin, Nodo};

impl Lista {
    fn suma(&self) -> i32 {
        match self {
            Nodo(v, resto) => v + resto.suma(),
            Fin => 0,
        }
    }
}

fn basico() {
    let b = Box::new(5); // el 5 vive en el heap
    println!("box = {b}, +1 = {}", *b + 1);

    let lista = Nodo(1, Box::new(Nodo(2, Box::new(Nodo(3, Box::new(Fin))))));
    println!("{lista:?} → suma {}", lista.suma());
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// Rc: conteo de referencias. El valor se libera cuando el último Rc desaparece.
fn intermedio() {
    let config = Rc::new(String::from("config compartida"));
    println!("dueños: {}", Rc::strong_count(&config)); // 1
    let servicio_a = Rc::clone(&config); // NO copia el String, solo suma 1 al contador
    {
        let servicio_b = Rc::clone(&config);
        println!("dueños: {} ({servicio_b})", Rc::strong_count(&config)); // 3
    }
    println!("dueños: {} ({servicio_a})", Rc::strong_count(&config)); // 2

    // Deref: lo que permite usar `*` y llamar métodos del tipo interno.
    let mi = MiBox::new(String::from("hola"));
    println!("len a través de Deref: {}", mi.len()); // MiBox<String> → &String automáticamente
}

struct MiBox<T>(T);
impl<T> MiBox<T> {
    fn new(x: T) -> Self {
        MiBox(x)
    }
}
impl<T> Deref for MiBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Rc<RefCell<T>>: varios dueños que pueden MODIFICAR. Weak: enlaces "hacia arriba".
#[derive(Debug)]
struct NodoArbol {
    valor: i32,
    padre: RefCell<Weak<NodoArbol>>, // Weak: el hijo no mantiene vivo al padre (evita ciclo)
    hijos: RefCell<Vec<Rc<NodoArbol>>>,
}

fn nodo(valor: i32) -> Rc<NodoArbol> {
    Rc::new(NodoArbol { valor, padre: RefCell::new(Weak::new()), hijos: RefCell::new(vec![]) })
}

fn agregar_hijo(padre: &Rc<NodoArbol>, hijo: Rc<NodoArbol>) {
    *hijo.padre.borrow_mut() = Rc::downgrade(padre);
    padre.hijos.borrow_mut().push(hijo);
}

fn avanzado() {
    // RefCell: `borrow()` / `borrow_mut()` comprueban las reglas en TIEMPO DE EJECUCIÓN.
    let historial = Rc::new(RefCell::new(Vec::<String>::new()));
    let logger = Rc::clone(&historial);
    logger.borrow_mut().push("evento 1".into()); // mutamos aunque `logger` no es `mut`
    historial.borrow_mut().push("evento 2".into());
    println!("historial: {:?}", historial.borrow());

    // Violación en runtime: dos borrow_mut a la vez → panic. `try_borrow_mut` lo evita.
    let _guardia = historial.borrow_mut();
    println!("¿segundo borrow_mut posible? {}", historial.try_borrow_mut().is_ok()); // false
    drop(_guardia);

    let raiz = nodo(1);
    let hoja = nodo(2);
    agregar_hijo(&raiz, Rc::clone(&hoja));
    let padre = hoja.padre.borrow().upgrade(); // Weak → Option<Rc>
    println!("padre de la hoja: {:?}", padre.map(|p| p.valor));
    println!("raíz: fuertes={} débiles={}", Rc::strong_count(&raiz), Rc::weak_count(&raiz));
    println!("hijos de la raíz: {:?}", raiz.hijos.borrow().iter().map(|h| h.valor).collect::<Vec<_>>());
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
    fn box_recursivo() {
        let l = Nodo(10, Box::new(Nodo(5, Box::new(Fin))));
        assert_eq!(l.suma(), 15);
    }

    #[test]
    fn rc_cuenta_duenos() {
        let a = Rc::new(1);
        let b = Rc::clone(&a);
        assert_eq!(Rc::strong_count(&a), 2);
        drop(b);
        assert_eq!(Rc::strong_count(&a), 1);
    }

    #[test]
    fn refcell_detecta_conflictos() {
        let c = RefCell::new(5);
        {
            let _r = c.borrow();
            assert!(c.try_borrow_mut().is_err());
        }
        *c.borrow_mut() += 1;
        assert_eq!(*c.borrow(), 6);
    }

    #[test]
    fn weak_no_mantiene_vivo() {
        let hoja = nodo(2);
        {
            let raiz = nodo(1);
            agregar_hijo(&raiz, Rc::clone(&hoja));
            assert!(hoja.padre.borrow().upgrade().is_some());
        } // raíz liberada: el Weak no la retuvo
        assert!(hoja.padre.borrow().upgrade().is_none());
    }
}
