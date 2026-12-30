# Compila só para conferir e lista os erros do meu crate.
cd C:/Users/Kaiqu/Desktop/Claude/pessoal/superoffice; CARGO_TARGET_DIR=target/office cargo check -j 4 -p so-office --message-format short > tests/office/saida/check.txt 2>&1; grep -c "error" tests/office/saida/check.txt; grep "error" tests/office/saida/check.txt | sed 's/crates.office.src.//' | cut -c1-260 | head -${1:-80}; date +%T
