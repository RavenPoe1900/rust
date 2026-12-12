//! Lección 20 · Colecciones: Vec, String, HashMap
//! Rust Book: capítulo 8

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
fn basico() {
    // Vec<T>: lista que crece, vive en el heap (≈ Array de JS).
    let mut numeros: Vec<i32> = Vec::new();
    numeros.push(10);
    numeros.push(20);
    let otros = vec![1, 2, 3]; // macro para crear con valores
    println!("{numeros:?} {otros:?} len={}", otros.len());

    // Acceso: `[i]` hace panic si no existe; `.get(i)` devuelve Option.
    println!("otros[0] = {}", otros[0]);
    println!("otros.get(99) = {:?}", otros.get(99));

    for n in &numeros {
        print!("{n} "); // `&` para recorrer sin mover el Vec
    }
    println!();

    // String: texto UTF-8 que crece. `&str`: vista prestada de un texto.
    let mut s = String::from("hola");
    s.push_str(" mundo");
    s.push('!');
    let unido = format!("{s} desde {}", "Rust"); // la forma más clara de concatenar
    println!("{unido}");
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// HashMap<K, V>: diccionario clave → valor (≈ Map de JS).
fn contar_palabras(texto: &str) -> HashMap<String, usize> {
    let mut conteo = HashMap::new();
    for palabra in texto.split_whitespace() {
        // Entry API: inserta 0 si no existe y devuelve &mut al valor.
        *conteo.entry(palabra.to_lowercase()).or_insert(0) += 1;
    }
    conteo
}

fn intermedio() {
    let mut stock: HashMap<&str, u32> = HashMap::new();
    stock.insert("manzana", 5);
    stock.insert("pera", 2);
    stock.insert("manzana", 7); // sobrescribe
    println!("manzanas: {:?}", stock.get("manzana"));
    println!("kiwis: {}", stock.get("kiwi").copied().unwrap_or(0));
    if let Some(peras) = stock.get_mut("pera") {
        *peras -= 1;
    }
    // ⚠️ HashMap NO garantiza orden al iterar.
    for (fruta, cant) in &stock {
        println!("  {fruta}: {cant}");
    }

    let conteo = contar_palabras("el gato y el perro y EL pez");
    println!("'el' aparece {} veces", conteo["el"]);

    // Texto: bytes vs caracteres
    let palabra = "año";
    println!("bytes={} chars={}", palabra.len(), palabra.chars().count()); // 4 vs 3
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Otras colecciones y operaciones útiles.
fn agrupar_por_inicial(palabras: &[&str]) -> BTreeMap<char, Vec<String>> {
    // BTreeMap mantiene las claves ORDENADAS.
    let mut grupos: BTreeMap<char, Vec<String>> = BTreeMap::new();
    for p in palabras {
        if let Some(inicial) = p.chars().next() {
            grupos.entry(inicial).or_default().push(p.to_string());
        }
    }
    grupos
}

fn avanzado() {
    // HashSet: valores únicos.
    let unicos: HashSet<i32> = [1, 2, 2, 3, 3, 3].into_iter().collect();
    println!("únicos: {} elementos", unicos.len());

    // VecDeque: cola de doble extremo (push/pop por ambos lados en O(1)).
    let mut cola = VecDeque::from([2, 3]);
    cola.push_front(1);
    cola.push_back(4);
    println!("cola: {cola:?}, sale: {:?}", cola.pop_front());

    // Operaciones in-place sobre Vec
    let mut v = vec![5, 1, 4, 1, 3, 9, 2];
    v.sort();
    v.dedup(); // quita duplicados consecutivos
    v.retain(|&x| x != 4); // conserva los que cumplen
    println!("ordenado sin dup y sin 4: {v:?}");

    let mut personas = vec![("ana", 30), ("luis", 25), ("eva", 35)];
    personas.sort_by_key(|&(_, edad)| edad);
    println!("por edad: {personas:?}");

    println!("{:?}", agrupar_por_inicial(&["pera", "manzana", "piña", "mango"]));

    // Capacidad: reservar evita realocaciones si sabes el tamaño.
    let mut grande = Vec::with_capacity(1000);
    grande.extend(0..1000);
    println!("len={} capacidad>={}", grande.len(), grande.capacity());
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
    fn vec_get_es_seguro() {
        let v = vec![1, 2, 3];
        assert_eq!(v.get(1), Some(&2));
        assert_eq!(v.get(10), None);
    }

    #[test]
    fn cuenta_palabras_sin_importar_mayusculas() {
        let c = contar_palabras("Hola hola HOLA mundo");
        assert_eq!(c["hola"], 3);
        assert_eq!(c["mundo"], 1);
        assert!(!c.contains_key("adiós"));
    }

    #[test]
    fn agrupa_ordenado() {
        let g = agrupar_por_inicial(&["pera", "ajo", "piña"]);
        let claves: Vec<char> = g.keys().copied().collect();
        assert_eq!(claves, vec!['a', 'p']);
        assert_eq!(g[&'p'], vec!["pera", "piña"]);
    }

    #[test]
    fn utf8() {
        assert_eq!("año".len(), 4);
        assert_eq!("año".chars().count(), 3);
    }
}
