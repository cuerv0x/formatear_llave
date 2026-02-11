use std::fs;
use std::io::{self, Write};

enum TipoLlave {
    OpenSsh,
    Rsa,
}

impl TipoLlave {
    fn encabezado(&self) -> &str {
        match self {
            TipoLlave::OpenSsh => "-----BEGIN OPENSSH PRIVATE KEY-----",
            TipoLlave::Rsa => "-----BEGIN RSA PRIVATE KEY-----",
        }
    }

    fn pie(&self) -> &str {
        match self {
            TipoLlave::OpenSsh => "-----END OPENSSH PRIVATE KEY-----",
            TipoLlave::Rsa => "-----END RSA PRIVATE KEY-----",
        }
    }

    fn nombre(&self) -> &str {
        match self {
            TipoLlave::OpenSsh => "OpenSSH",
            TipoLlave::Rsa => "RSA",
        }
    }
}

fn formatear_llave(llave_bruta: &str, tipo: &TipoLlave) -> String {
    let simbolos_no_deseados = [
        '"', '\'', ',', ';', ':', '|', '\\', '!', '@', '#', '$', '%', '^',
        '&', '*', '(', ')', '[', ']', '{', '}', '<', '>', '?',
    ];

    let mut contenido: String = llave_bruta
        .chars()
        .filter(|c| !simbolos_no_deseados.contains(c))
        .collect();

    contenido = contenido
        .replace(tipo.encabezado(), "")
        .replace(tipo.pie(), "")
        .replace('\n', "")
        .replace(' ', "");
    let contenido = contenido.trim();

    let lineas: Vec<&str> = contenido
        .as_bytes()
        .chunks(64)
        .map(|c| std::str::from_utf8(c).expect("UTF-8 válido"))
        .collect();

    format!(
        "{}\n{}\n{}\n",
        tipo.encabezado(),
        lineas.join("\n"),
        tipo.pie()
    )
}

fn leer_llave_desde_archivo(nombre_archivo: &str) -> Result<String, String> {
    fs::read_to_string(nombre_archivo).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            format!("Archivo '{}' no encontrado.", nombre_archivo)
        } else {
            format!("Error al leer el archivo: {}", e)
        }
    })
}

fn leer_linea(indicacion: &str) -> String {
    print!("{}", indicacion);
    io::stdout().flush().expect("Error al vaciar stdout");
    let mut entrada = String::new();
    io::stdin()
        .read_line(&mut entrada)
        .expect("Error al leer la entrada");
    entrada.trim().to_string()
}

fn main() {
    println!("¿Qué tipo de llave desea formatear?");
    println!("1. Llave privada OpenSSH");
    println!("2. Llave privada RSA");

    let tipo_llave = match leer_linea("Ingrese su opción (1 o 2): ").as_str() {
        "1" => TipoLlave::OpenSsh,
        "2" => TipoLlave::Rsa,
        _ => {
            eprintln!("Opción inválida. Saliendo.");
            return;
        }
    };

    let llave_bruta = if leer_linea("¿Desea leer la llave desde un archivo? (s/n): ")
        .to_lowercase()
        == "s"
    {
        let nombre_archivo = leer_linea("Ingrese el nombre del archivo (ej. llave.txt): ");
        match leer_llave_desde_archivo(&nombre_archivo) {
            Ok(contenido) => contenido,
            Err(e) => {
                eprintln!("{}", e);
                return;
            }
        }
    } else {
        leer_linea(&format!(
            "Ingrese su llave {} en bruto (como sea que se vea): ",
            tipo_llave.nombre()
        ))
    };

    let llave_formateada = formatear_llave(&llave_bruta, &tipo_llave);

    println!("\nLlave {} formateada:\n", tipo_llave.nombre());
    println!("{}", llave_formateada);

    if leer_linea("¿Desea guardar la llave formateada en un archivo? (s/n): ")
        .to_lowercase()
        == "s"
    {
        let nombre_archivo = leer_linea("Ingrese el nombre del archivo (ej. id_rsa): ");
        match fs::write(&nombre_archivo, &llave_formateada) {
            Ok(_) => println!("\nLlave guardada en '{}'", nombre_archivo),
            Err(e) => eprintln!("Error al guardar el archivo: {}", e),
        }
    }
}
