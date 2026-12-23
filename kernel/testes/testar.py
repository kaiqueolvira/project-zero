"""Prova automática da trilha K no QEMU. Sai com 0 se tudo passou e 1 se algo falhou.

Uso: python testes/testar.py [--sem-compilar] [nome do caso...]
"""

import os
import re
import subprocess
import sys
import tempfile
import time
import traceback
from pathlib import Path

from maquina import CERTO, ERRADO, HARDWARE, Maquina

RAIZ = Path(__file__).resolve().parent.parent
ALVO = RAIZ / "target"


def compilar():
    def cargo(*a, nome=None):
        amb = dict(os.environ)
        amb.pop("BASCULANTE_NOME", None)
        if nome:
            amb["BASCULANTE_NOME"] = nome
        subprocess.run(["cargo", "build", "-j", "2", "--release", *a], cwd=RAIZ, env=amb, check=True)

    cargo("-p", "basculante-boot", "--target", "x86_64-unknown-uefi")
    kernel = ALVO / "x86_64-unknown-none/release/basculante-nucleo"
    # O mesmo kernel com outro nome, para provar a escolha entre dois.
    cargo("-p", "basculante-nucleo", "--target", "x86_64-unknown-none", nome="reserva")
    (ALVO / "reserva.elf").write_bytes(kernel.read_bytes())
    cargo("-p", "basculante-nucleo", "--target", "x86_64-unknown-none")
    (ALVO / "kernel.elf").write_bytes(kernel.read_bytes())
    cargo("-p", "basculante-usuario", "--target", "x86_64-unknown-none")


def disco(config, **troca):
    a = {
        "EFI/BOOT/BOOTX64.EFI": (
            ALVO / "x86_64-unknown-uefi/release/basculante-boot.efi"
        ).read_bytes(),
        "bascula/boot.cfg": config.encode(),
        "bascula/kernel.elf": (ALVO / "kernel.elf").read_bytes(),
        "bascula/reserva.elf": (ALVO / "reserva.elf").read_bytes(),
    }
    a.update({f"bascula/{k}.elf": v for k, v in troca.items()})
    return a


PROGRAMAS = ALVO / "x86_64-unknown-none/release"


def com_programas(*nomes, opcoes="teste"):
    """Disco cujo kernel inicia o primeiro programa da lista."""
    lista = " ".join(f"\\bascula\\{n}.elf" for n in nomes)
    return disco(
        config(opcoes, extra=f"modulos = {lista}\n"),
        **{n: (PROGRAMAS / n).read_bytes() for n in nomes},
    )


def config(opcoes="teste", padrao="principal", espera=0, extra=""):
    linha = (f"opcoes = {opcoes}\n" if opcoes else "") + extra
    return (
        f"padrao = {padrao}\nespera = {espera}\n"
        f"[principal]\nnome = Basculante\nkernel = \\bascula\\kernel.elf\n{linha}"
        f"[reserva]\nnome = Reserva\nkernel = \\bascula\\reserva.elf\n{linha}"
    )


def tem(texto, *trechos):
    for t in trechos:
        assert t in texto, f"faltou {t!r}"


def caso_inicio(pasta):
    """Boot, memória, relógio e fim com código certo."""
    # O tempo da máquina virtual segue as instruções, não o relógio do computador. Sem isso, uma
    # pausa do QEMU em computador ocupado perde pulsos e reprova um kernel certo.
    tempo = [] if HARDWARE else ["-icount", "shift=2,sleep=off"]
    with Maquina(pasta, disco(config()), tempo) as m:
        assert m.esperar_fim() == CERTO, "código de saída errado"
        t = m.texto()
    tem(t, "kernel principal no ar", "memória virtual: ok", "processadores: 4 ligados de 4", "RESULTADO: certo")
    ms, maior = map(int, re.search(r"64 pulsos em (\d+) ms, maior intervalo (\d+) us", t).groups())
    if HARDWARE:
        # O Windows pode pausar a máquina virtual, então só dá para conferir o grosso.
        assert ms >= 950, f"64 pulsos deveriam levar 1000 ms, levaram {ms}"
        return
    assert 990 <= ms <= 1010, f"64 pulsos deveriam levar 1000 ms, levaram {ms}"
    assert 15_450 <= maior <= 15_800, f"algum pulso atrasou: {maior} us entre dois deles"


def caso_tela(pasta):
    """O texto do kernel aparece na tela."""
    with Maquina(pasta, disco(config(opcoes=""))) as m:
        m.esperar_texto("Pronto.")
        largura, altura, p = m.foto()
        letras = sum(p[i : i + 3] == b"\xe8\xee\xf4" for i in range(0, len(p), 3))
        fundo = sum(p[i : i + 3] == b"\x10\x1c\x2c" for i in range(0, len(p), 3))
    assert letras > 1000, f"só {letras} pixels de texto"
    assert letras + fundo == largura * altura, "há pixels que o kernel não desenhou"


def caso_menu(pasta):
    """A tecla 2 escolhe o segundo kernel."""
    with Maquina(pasta, disco(config(espera=30))) as m:
        m.esperar_texto("2) Reserva")
        m.tecla("2")
        assert m.esperar_fim() == CERTO
        tem(m.texto(), "kernel reserva no ar")


def caso_padrao(pasta):
    """Sem tecla, o padrão entra quando o tempo acaba."""
    with Maquina(pasta, disco(config(padrao="reserva", espera=1))) as m:
        assert m.esperar_fim() == CERTO
        tem(m.texto(), "2) Reserva (padr", "kernel reserva no ar")


def caso_falha(pasta):
    """Uma falha no kernel é informada e o código de saída é de erro."""
    with Maquina(pasta, disco(config(opcoes="teste falha"))) as m:
        assert m.esperar_fim() == ERRADO, "a falha não virou código de erro"
        tem(m.texto(), "falha de página", "endereço 0x100000", "RESULTADO: errado")


def caso_disco_ruim(pasta):
    """Configuração ou kernel inválido gera mensagem, não travamento."""
    bom = (ALVO / "kernel.elf").read_bytes()
    for i, (a, texto) in enumerate(
        [
            (disco("[a]\nchave = 1\n"), "linha 2: ChaveDesconhecida"),
            (disco(config(), kernel=b"MZ" + bom[2:]), "NaoEElf"),
            (disco(config(), kernel=bom[:5000]), "Curto"),
            (disco("[a]\nkernel = \\nada.elf\n"), "ERRO no boot"),
        ]
    ):
        p = Path(pasta) / str(i)
        p.mkdir()
        with Maquina(p, a) as m:
            m.esperar_texto(texto)
            assert "no ar" not in m.texto()


def caso_programas(pasta):
    """Isolamento, objetos, divisão do tempo e memória, testados de dentro de um programa."""
    with Maquina(pasta, com_programas("geral", "invalido", "alterna")) as m:
        assert m.esperar_fim(150) == CERTO
        t = m.texto()
    tem(t, "acesso true", "execução true", "[geral] tudo certo", "terminou com 0")
    # O processador imitado não gera os 5 erros de SSE; o de verdade precisa gerar todos.
    tem(t, "36 ações proibidas" if HARDWARE else "31 ações proibidas")
    print("   ", *re.findall(r"\[geral\] (.*)", t), sep="\n    ")


def caso_rastro(pasta):
    """Milhares de operações de memória dão as respostas que o Windows deu."""
    with Maquina(pasta, com_programas("rastro")) as m:
        assert m.esperar_fim(100) == CERTO
        t = m.texto()
    print("   ", re.search(r"\[rastro\] (.*)", t)[1])


def caso_objetos(pasta):
    """Eventos, mutex, semáforos, threads e handles respondem como o Windows respondeu."""
    with Maquina(pasta, com_programas("objetos")) as m:
        assert m.esperar_fim(100) == CERTO
        t = m.texto()
    print("   ", re.search(r"\[objetos\] (.*)", t)[1])


def caso_familia(pasta):
    """Processos que criam processos, jobs e prioridades respondem como no Windows."""
    with Maquina(pasta, com_programas("familia")) as m:
        assert m.esperar_fim(100) == CERTO
        t = m.texto()
    print("   ", re.search(r"\[familia\] (.*)", t)[1])


def caso_relogio(pasta):
    """O relógio do kernel acompanha o do computador, com todos os processadores conferindo.

    BASCULANTE_MINUTOS muda a duração; a prova de K01 pede 60."""
    minutos = float(os.environ.get("BASCULANTE_MINUTOS", "0.6"))
    pontos, atrasos = [], []
    with Maquina(pasta, com_programas("relogio")) as m:
        fim = time.monotonic() + minutos * 60 + 15
        while time.monotonic() < fim:
            assert m.processo.poll() is None, m.texto()[-1500:]
            achados = re.findall(r"\[relogio\] (\d+) ms, 4 processadores, maior atraso (\d+)", m.texto())
            if len(achados) > len(pontos):
                pontos.append((time.monotonic(), int(achados[-1][0]) / 1000))
                atrasos.append(int(achados[-1][1]))
                assert len(achados) == len(pontos), "o teste perdeu uma linha"
            time.sleep(0.02)
    durou, contou = (pontos[-1][i] - pontos[0][i] for i in (0, 1))
    # Cada ponto pode chegar um pouco depois; o erro não pode crescer com o tempo.
    pior = max(abs((h - pontos[0][0]) - (k - pontos[0][1])) for h, k in pontos)
    assert contou >= minutos * 60 - 15, f"só {contou} s"
    print(
        f"    {durou:.2f} s no computador, {contou:.2f} s no kernel; pior diferença {pior * 1000:.0f} ms"
        f" em {len(pontos)} pontos; maior atraso ao acordar {max(atrasos)} ms"
    )
    assert abs(durou - contou) <= 0.2 and pior <= 1, "o relógio se afastou"


def disco_de_troca(pasta, opcoes):
    with open(Path(pasta) / "troca.img", "wb") as f:
        f.write(b"BASCULANTE TROCA")
        f.truncate(96 << 20)
    return ["-blockdev", opcoes, "-device", "virtio-blk-pci,drive=troca,rerror=report"]


def caso_troca_ruim(pasta):
    """O disco não devolve uma página: só um programa morre."""
    # Cada página ocupa 8 setores; este é o começo da página 1000 do disco.
    extras = disco_de_troca(
        pasta,
        "driver=blkdebug,node-name=troca,image.driver=file,image.filename=troca.img,"
        "inject-error.0.event=none,inject-error.0.iotype=read,inject-error.0.sector=8000,inject-error.0.once=on",
    )
    with Maquina(pasta, com_programas("troca"), extras) as m:
        assert m.esperar_fim(240) == CERTO
        t = m.texto()
    tem(t, "o disco falhou no lugar 1000", "encerrado: 0xc0000017", "o outro terminou certo")


def caso_troca(pasta):
    """Dois processos usam mais memória do que existe; as páginas vão ao disco e voltam iguais."""
    extras = disco_de_troca(pasta, "driver=file,node-name=troca,filename=troca.img")
    with Maquina(pasta, com_programas("troca"), extras) as m:
        assert m.esperar_fim(240) == CERTO
        t = m.texto()
    print("   ", re.search(r"\[troca\] (.*)", t)[1])


def caso_duplas(pasta):
    """Dois processos isolados se alternam e leem o teclado; o ponteiro segue o mouse."""
    with Maquina(pasta, com_programas("duplas", "alterna")) as m:
        for i, letra in enumerate("abcdef"):
            # Os dois precisam estar na fila, ou ter terminado, para a ordem ser conferida.
            m.esperar_condicao(
                lambda t: t.count("] esperando tecla") >= min(i + 2, 6), "programas à espera"
            )
            m.tecla(letra)
            m.esperar_texto(f"] leu {letra}\n")
        m.esperar_texto("[duplas] mexa o mouse")
        m.mouse(x=40, y=25)
        time.sleep(0.3)
        for botao in ("wheel-up", "wheel-up", "wheel-up", "wheel-down"):
            m.mouse(botao=botao)
            time.sleep(0.1)
        m.mouse(botao="left")
        assert m.esperar_fim() == CERTO
        t = m.texto()
    voltas = re.findall(r"\[([AB])\] volta", t)
    assert voltas.count("A") == voltas.count("B") == 12
    trocas = sum(x != y for x, y in zip(voltas, voltas[1:]))
    assert trocas >= 6, f"só {trocas} trocas entre os processos: {voltas}"
    enderecos = set(re.findall(r"variável em (\S+)", t))
    assert len(enderecos) == 1, f"deveriam usar o mesmo endereço: {enderecos}"
    quem = re.findall(r"\[([AB])\] leu", t)
    assert quem.count("A") == quem.count("B") == 3, f"teclas mal divididas: {quem}"
    tem(t, "ponteiro em 40, 25, botões 1, roda 2")
    print(f"    {trocas} trocas em 24 voltas; teclas lidas por {''.join(quem)}")


def caso_toque(pasta):
    """Dois dedos ao mesmo tempo e um terceiro contato chegam ao programa, em pixels."""
    with Maquina(pasta, com_programas("toque"), ["-device", "virtio-multitouch-pci"]) as m:
        m.esperar_texto("[toque] toque a tela")
        largura, altura = map(int, re.search(r"tela: (\d+) x (\d+)", m.texto()).groups())
        passos = [
            ("begin", 0, 10, 0x4000, 0x4000, "baixou"),
            ("begin", 1, 11, 0, 0x7FFF, "baixou"),
            ("update", 0, 10, 0x2000, 0x6000, "moveu"),
            ("end", 0, -1, None, None, "subiu"),
            ("begin", 0, 12, 0x7FFF, 0, "baixou"),
            ("end", 1, -1, None, None, "subiu"),
            ("end", 0, -1, None, None, "subiu"),
        ]
        esperado, onde = [], {}
        for tipo, dedo, contato, x, y, nome in passos:
            m.toque(tipo, dedo, contato, x, y)
            if x is not None:
                onde[dedo] = (x * largura // 0x8000, y * altura // 0x8000)
            esperado.append(f"[toque] dedo {dedo} {nome} em {onde[dedo][0]}, {onde[dedo][1]}")
            m.esperar_texto(esperado[-1])
        assert m.esperar_fim() == CERTO
        visto = re.findall(r"^\[toque\] dedo.*", m.texto(), re.M)
    assert visto == esperado, visto


def lista_pci(barramentos):
    for b in barramentos:
        for d in b["devices"]:
            yield (
                f"{b['bus']:02x}:{d['slot']:02x}.{d['function']} "
                f"{d['id']['vendor']:04x}:{d['id']['device']:04x} "
                f"classe {d['class_info']['class']:04x}"
            )
            if "bus" in (p := d.get("pci_bridge", {})):
                yield from lista_pci([{"bus": p["bus"]["secondary"], "devices": p["devices"]}])


def caso_dispositivos(pasta):
    """PCI igual ao do QEMU; disco lido e gravado; pacote enviado e recebido; imagem mostrada."""
    pasta = Path(pasta)
    segundo = os.urandom(512)
    marca = b"BASCULANTE DISCO DE TESTE".ljust(512, b"\0")
    (pasta / "dados.img").write_bytes((marca + segundo).ljust(1 << 20, b"\0"))
    extras = [
        "-drive", "if=none,id=dados,format=raw,file=dados.img",
        "-device", "virtio-blk-pci,drive=dados",
        "-netdev", "user,id=rede,restrict=on", "-device", "virtio-net-pci,netdev=rede",
        "-object", "filter-dump,id=copia,netdev=rede,file=rede.pcap",
        "-device", "virtio-gpu-pci,id=placa",
        # Uma ponte com um dispositivo atrás, para provar a busca em outros barramentos.
        "-device", "pcie-root-port,id=ponte,chassis=1", "-device", "virtio-rng-pci,bus=ponte",
    ]
    with Maquina(pasta, disco(config(opcoes="")), extras) as m:
        m.esperar_texto("Pronto.")
        t = m.texto()
        esperado = sorted(lista_pci(m.controle("query-pci")))
        largura, altura, p = m.foto("placa.ppm", device="placa")
        m.controle("quit")
        m.esperar_fim()
    assert "FALHOU" not in t, re.search(r".*FALHOU.*", t)[0]
    visto = sorted(x[:-2] for x in re.findall(r"^pci (.*)$", t, re.M))
    assert visto == esperado, f"\nkernel: {visto}\nQEMU:   {esperado}"
    tem(t, "disco: 2048 setores", "leitura e gravação certas", "rede: resposta recebida")
    assert int(re.search(r"certas, (\d+) interrup", t)[1]) >= 5, "o disco não interrompeu"
    dados = (pasta / "dados.img").read_bytes()
    assert dados[:512] == marca and dados[512:1024] == segundo == dados[1024:1536]
    assert not any(dados[1536:]), "gravou onde não devia"
    pergunta = bytes.fromhex("0806000108000604 0001".replace(" ", ""))
    assert pergunta in (pasta / "rede.pcap").read_bytes(), "o pacote não saiu"
    assert (largura, altura) == (640, 480), (largura, altura)
    cores = [p[(y * 640 + 320) * 3 :][:3].hex() for y in (60, 180, 300, 420)]
    assert cores == ["d04a3a", "3aa85a", "3a6ad0", "e0b830"], cores
    print(f"    {len(visto)} dispositivos PCI iguais aos do QEMU")


def principal(argumentos):
    casos = {k[5:]: v for k, v in globals().items() if k.startswith("caso_")}
    pedidos = [a for a in argumentos if not a.startswith("--")]
    if ruins := [p for p in pedidos if p not in casos]:
        raise SystemExit(f"caso desconhecido: {ruins}. Existem: {list(casos)}")
    if "--sem-compilar" not in argumentos:
        compilar()
    falhas = 0
    for nome in pedidos or casos:
        with tempfile.TemporaryDirectory(prefix="basculante-") as pasta:
            inicio = time.monotonic()
            try:
                casos[nome](pasta)
                r = "certo"
            except Exception as e:
                falhas += 1
                r = f"FALHOU: {e or type(e).__name__}"
                if not isinstance(e, AssertionError):
                    traceback.print_exc()
                for s in [*Path(pasta).rglob("serial.txt"), *Path(pasta).rglob("qemu.txt")]:
                    print(f"--- {s.name}\n{s.read_bytes().decode('utf-8', 'replace')[-3000:]}\n---")
            print(f"{nome}: {r} ({time.monotonic() - inicio:.1f} s)", flush=True)
    print("TUDO CERTO" if not falhas else f"{falhas} caso(s) com falha")
    return 1 if falhas else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(principal(sys.argv[1:]))
