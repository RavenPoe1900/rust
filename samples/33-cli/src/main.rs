//! Lección 33 · CLI con clap
//!
//! clap genera el parser de argumentos, el `--help` y los mensajes de error
//! a partir de un struct. Pruébalo:
//!   cargo run -p cli -- --help
//!   cargo run -p cli -- saludar Ana -n 2 --gritar          (🟢 básico)
//!   cargo run -p cli -- convertir 100 --de c --a f              (🟡 intermedio)
//!   cargo run -p cli -- -v tareas agregar "aprender rust" -p alta (🔴 avanzado)

use clap::{Args, Parser, Subcommand, ValueEnum};

/// Herramienta de ejemplo de la lección 33.  ← este doc comment aparece en --help
#[derive(Parser, Debug)]
#[command(name = "cli", version, about)]
struct Cli {
    /// Muestra más información (flag global: vale en cualquier subcomando)
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand, Debug)]
enum Comando {
    Saludar(Saludar),
    Convertir(Convertir),
    /// Gestiona tareas (subcomandos anidados)
    #[command(subcommand)]
    Tareas(Tareas),
}

// ─────────────────────────── 🟢 BÁSICO ───────────────────────────
// Argumento posicional + opción con valor por defecto + flag booleano.
/// Saluda a alguien
#[derive(Args, Debug)]
struct Saludar {
    /// Nombre de la persona
    nombre: String,
    /// Cuántas veces saludar
    #[arg(short = 'n', long, default_value_t = 1)] // `-v` ya lo usa --verbose
    veces: u8,
    /// En mayúsculas
    #[arg(long)]
    gritar: bool,
}

fn saludar(args: &Saludar) -> Vec<String> {
    let texto = format!("¡Hola, {}!", args.nombre);
    let texto = if args.gritar { texto.to_uppercase() } else { texto };
    vec![texto; args.veces as usize]
}

// ─────────────────────────── 🟡 INTERMEDIO ───────────────────────────
// ValueEnum: el usuario solo puede elegir valores válidos (clap valida y lista opciones).
// Validación de rangos con `value_parser`.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq)]
enum Unidad {
    #[value(name = "c")]
    Celsius,
    #[value(name = "f")]
    Fahrenheit,
    #[value(name = "k")]
    Kelvin,
}

/// Convierte temperaturas
#[derive(Args, Debug)]
struct Convertir {
    /// Valor a convertir
    #[arg(allow_negative_numbers = true)]
    valor: f64,
    #[arg(long, value_enum)]
    de: Unidad,
    #[arg(long, value_enum)]
    a: Unidad,
    /// Decimales del resultado (0-6)
    #[arg(short, long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(0..=6))]
    decimales: u8,
}

fn convertir(valor: f64, de: Unidad, a: Unidad) -> f64 {
    let celsius = match de {
        Unidad::Celsius => valor,
        Unidad::Fahrenheit => (valor - 32.0) * 5.0 / 9.0,
        Unidad::Kelvin => valor - 273.15,
    };
    match a {
        Unidad::Celsius => celsius,
        Unidad::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
        Unidad::Kelvin => celsius + 273.15,
    }
}

// ─────────────────────────── 🔴 AVANZADO ───────────────────────────
// Subcomandos anidados, opciones repetibles y argumentos que dependen de otros.
#[derive(Subcommand, Debug)]
enum Tareas {
    /// Agrega una tarea
    Agregar {
        titulo: String,
        #[arg(short, long, value_enum, default_value_t = Prioridad::Media)]
        prioridad: Prioridad,
        /// Etiquetas (se puede repetir: -e casa -e urgente)
        #[arg(short, long)]
        etiqueta: Vec<String>,
    },
    /// Lista tareas
    Listar {
        /// Solo las pendientes
        #[arg(long, conflicts_with = "todas")]
        pendientes: bool,
        #[arg(long)]
        todas: bool,
    },
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq)]
enum Prioridad {
    Baja,
    Media,
    Alta,
}

fn ejecutar(cli: &Cli) -> Vec<String> {
    let mut salida = Vec::new();
    if cli.verbose {
        salida.push(format!("[debug] {cli:?}"));
    }
    match &cli.comando {
        Comando::Saludar(args) => salida.extend(saludar(args)),
        Comando::Convertir(c) => {
            let r = convertir(c.valor, c.de, c.a);
            salida.push(format!("{} {:?} = {:.*} {:?}", c.valor, c.de, c.decimales as usize, r, c.a));
        }
        Comando::Tareas(Tareas::Agregar { titulo, prioridad, etiqueta }) => {
            salida.push(format!("✔ '{titulo}' [{prioridad:?}] etiquetas={etiqueta:?}"));
        }
        Comando::Tareas(Tareas::Listar { pendientes, .. }) => {
            let filtro = if *pendientes { "pendientes" } else { "todas" };
            salida.push(format!("(lista de tareas: {filtro})"));
        }
    }
    salida
}

fn main() {
    // `parse()` lee std::env::args; si hay error, imprime ayuda y sale con código 2.
    let cli = Cli::parse();
    for linea in ejecutar(&cli) {
        println!("{linea}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // `try_parse_from` permite probar el parser sin ejecutar el binario.
    fn cli(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("cli").chain(args.iter().copied()))
    }

    #[test]
    fn estructura_valida() {
        use clap::CommandFactory;
        Cli::command().debug_assert(); // detecta errores de configuración de clap
    }

    #[test]
    fn basico() {
        let c = cli(&["saludar", "ana", "-v", "--veces", "2", "--gritar"]).unwrap();
        assert!(c.verbose);
        assert_eq!(ejecutar(&c)[1..], ["¡HOLA, ANA!", "¡HOLA, ANA!"]);
    }

    #[test]
    fn intermedio() {
        assert_eq!(convertir(100.0, Unidad::Celsius, Unidad::Fahrenheit), 212.0);
        assert_eq!(convertir(0.0, Unidad::Kelvin, Unidad::Celsius), -273.15);
        assert!(cli(&["convertir", "1", "--de", "x", "--a", "c"]).is_err()); // unidad inválida
        assert!(cli(&["convertir", "1", "--de", "c", "--a", "f", "-d", "9"]).is_err()); // fuera de rango
        assert!(cli(&["convertir", "-40", "--de", "c", "--a", "f"]).is_ok()); // número negativo
    }

    #[test]
    fn avanzado() {
        let c = cli(&["tareas", "agregar", "x", "-p", "alta", "-e", "a", "-e", "b"]).unwrap();
        assert_eq!(ejecutar(&c), ["✔ 'x' [Alta] etiquetas=[\"a\", \"b\"]"]);
        assert!(cli(&["tareas", "listar", "--pendientes", "--todas"]).is_err()); // conflicts_with
    }
}
