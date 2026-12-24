//! O que o registro do sistema tem antes de alguém mexer nele.

use super::arvore::{Arvore, Mudanca, Nome, RAIZ};
use crate::tempo;

pub const MAQUINA: &str = "Machine";
/// O usuário deste sistema, no formato que os programas esperam.
pub const USUARIO: &str = "User\\S-1-5-21-1000-1000-1000-1001";
pub const USUARIOS: &str = "User";
pub const CONFIGURACAO: &str = "Machine\\SYSTEM\\CurrentControlSet\\Hardware Profiles\\Current";

enum V {
    Texto(&'static str),
    Expandir(&'static str),
    Numero(u32),
}
use V::{Expandir, Numero, Texto};

/// Chave, valor e conteúdo. `~` é a do usuário, e valor vazio com texto vazio só cria a chave.
const CONTEUDO: &[(&str, &str, V)] = &[
    ("Machine\\BCD00000000", "", Texto("")),
    ("Machine\\HARDWARE", "", Texto("")),
    ("Machine\\SAM", "", Texto("")),
    ("Machine\\SECURITY", "", Texto("")),
    ("Machine\\SOFTWARE\\Classes\\.txt", "", Texto("txtfile")),
    (
        "Machine\\SOFTWARE\\Classes\\txtfile",
        "",
        Texto("Documento de texto"),
    ),
    (
        "Machine\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion",
        "ProgramFilesDir",
        Texto("C:\\Program Files"),
    ),
    (
        "Machine\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion",
        "CommonFilesDir",
        Texto("C:\\Program Files\\Common Files"),
    ),
    (
        "Machine\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run",
        "",
        Texto(""),
    ),
    (
        "Machine\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall",
        "",
        Texto(""),
    ),
    (
        "Machine\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        "ProductName",
        Texto("Basculante"),
    ),
    (
        "Machine\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        "CurrentVersion",
        Texto("6.3"),
    ),
    (
        "Machine\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        "CurrentMajorVersionNumber",
        Numero(10),
    ),
    (
        "Machine\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        "CurrentMinorVersionNumber",
        Numero(0),
    ),
    (
        "Machine\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
        "SystemRoot",
        Texto("C:\\Windows"),
    ),
    (
        "Machine\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment",
        "ComSpec",
        Expandir("%SystemRoot%\\system32\\cmd.exe"),
    ),
    (
        "Machine\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment",
        "OS",
        Texto("Windows_NT"),
    ),
    (
        "Machine\\SYSTEM\\CurrentControlSet\\Services",
        "",
        Texto(""),
    ),
    (
        "Machine\\SYSTEM\\CurrentControlSet\\Hardware Profiles\\Current\\Software",
        "",
        Texto(""),
    ),
    ("User\\.DEFAULT\\Software", "", Texto("")),
    ("~\\Control Panel\\Desktop", "", Texto("")),
    ("~\\Environment", "", Texto("")),
    (
        "~\\Software\\Classes\\Local Settings\\Software",
        "",
        Texto(""),
    ),
    (
        "~\\Software\\Microsoft\\Windows\\CurrentVersion\\Run",
        "",
        Texto(""),
    ),
];

pub fn partes(caminho: &str) -> Vec<Nome> {
    caminho
        .split('\\')
        .map(|p| p.encode_utf16().collect())
        .collect()
}

pub fn arvore() -> Arvore {
    let (mut a, agora) = (Arvore::nova(), tempo::agora());
    for (chave, nome, conteudo) in CONTEUDO {
        let mut no = RAIZ;
        for p in partes(&chave.replace('~', USUARIO)) {
            no = a[no].filha(&p).unwrap_or_else(|| {
                let (mae, classe) = (no, Nome::new());
                let (volatil, ligacao) = (false, false);
                a.aplicar(
                    Mudanca::Criar {
                        mae,
                        nome: p.clone(),
                        classe,
                        volatil,
                        ligacao,
                    },
                    agora,
                );
                a[mae].filha(&p).expect("acabou de ser criada")
            });
        }
        let texto = |t: &str| {
            t.encode_utf16()
                .chain([0])
                .flat_map(u16::to_le_bytes)
                .collect()
        };
        let (tipo, dados) = match conteudo {
            Texto("") if nome.is_empty() => continue,
            Texto(t) => (1, texto(t)),
            Expandir(t) => (2, texto(t)),
            Numero(n) => (4, n.to_le_bytes().to_vec()),
        };
        let nome = nome.encode_utf16().collect();
        a.aplicar(
            Mudanca::Gravar {
                no,
                nome,
                tipo,
                dados,
            },
            agora,
        );
    }
    a
}
