"""Prova automática da trilha K no QEMU. Sai com 0 se tudo passou e 1 se algo falhou.

Uso: python testes/testar.py [--sem-compilar] [nome do caso...]
"""

import os
import random
import re
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time
import traceback
from pathlib import Path

import assinar
import despejo
import ntfs
import volume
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
    # Um driver no formato do Windows, que vai dentro de um dos programas.
    subprocess.run(["cargo", "build", "--offline", "--release"], cwd=RAIZ / "driver-exemplo", check=True)
    cargo("-p", "basculante-usuario", "--target", "x86_64-unknown-none")
    cargo("-p", "basculante-comum", "--example", "volume")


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


VOLUME = ALVO / "release/examples" / ("volume.exe" if os.name == "nt" else "volume")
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


def caso_editar(pasta):
    """Pelo menu, muda o kernel, as opções e a tela de uma entrada, só para esta partida."""
    a = disco(config(opcoes="", espera=30))
    with Maquina(pasta, a) as m:
        m.esperar_texto("E edita")
        for t in ("e", "1"):
            m.tecla(t)
        m.esperar_texto("kernel = \\bascula\\kernel.elf")
        # Desiste, volta ao menu e começa de novo; um valor errado não é aceito.
        m.tecla("esc")
        m.esperar_condicao(lambda t: t.count("E edita") == 2, "o menu outra vez")
        for t in ("e", "ret"):
            m.tecla(t)
        m.esperar_condicao(lambda t: t.count("kernel = ") == 2, "a edição outra vez")
        for t in ["backspace"] * 10 + [*"reserva", "dot", *"elf", "ret", "ret", *"testar", "ret"]:
            m.tecla(t)
        m.esperar_texto("Não serve: ValorInvalido")
        for t in [*"teste", "ret", *"800x600", "ret"]:
            m.tecla(t)
        assert m.esperar_fim() == CERTO
        tem(m.texto(), "kernel reserva no ar", "tela: 800 x 600")


def caso_modo_de_tela(pasta):
    """A tela fica do tamanho pedido ou, se não houver, do maior que cabe nele."""
    for i, (pedido, certo) in enumerate([
        ("800x600", lambda t: t == (800, 600)),
        ("1000x700", lambda t: 640 <= t[0] <= 1000 and 480 <= t[1] <= 700),
        ("100x100", lambda t: t[0] >= 640),
    ]):
        p = Path(pasta) / str(i)
        p.mkdir()
        with Maquina(p, disco(config(opcoes="", extra=f"tela = {pedido}\n"))) as m:
            m.esperar_texto("Pronto.")
            tamanho = m.foto()[:2]
        assert certo(tamanho), f"pediu {pedido} e ficou {tamanho}"
        assert ("A tela não aceita" in m.texto()) == (pedido == "100x100")
        print(f"    {pedido}: {tamanho[0]}x{tamanho[1]}")


def caso_lembrar(pasta):
    """A última escolha vira o padrão da próxima partida; um arquivo estragado é ignorado."""
    a = disco("lembrar = sim\n" + config(espera=2))
    with Maquina(pasta, a, boot_grava=True) as m:
        m.esperar_texto("1) Basculante (padr")
        m.tecla("2")
        assert m.esperar_fim() == CERTO
        tem(m.texto(), "kernel reserva no ar")
    with Maquina(pasta, None, boot_grava=True) as m:
        assert m.esperar_fim() == CERTO
        tem(m.texto(), "2) Reserva (padr", "kernel reserva no ar")
    a["bascula/ultima.txt"] = b"\xff\xfenada"
    with Maquina(pasta, a) as m:
        assert m.esperar_fim() == CERTO
        tem(m.texto(), "1) Basculante (padr", "kernel principal no ar")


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


def caso_x2apic(pasta):
    """Controlador de interrupções no modo x2APIC, e um processador que só ele alcança."""
    cpu = ["-cpu", "qemu64,+smep,+smap,+x2apic"]
    # Dois soquetes de 129 núcleos: o segundo soquete começa no número 256.
    longe = ["-smp", "1,sockets=2,cores=129,threads=1,maxcpus=258",
             "-device", "qemu64-x86_64-cpu,smep=on,smap=on,x2apic=on,socket-id=1,core-id=0,thread-id=0"]
    for nome, extras, n in [("quatro", cpu, 4), ("longe", cpu + longe, 2)]:
        with Maquina(pasta, com_programas("eventos"), extras) as m:
            assert m.esperar_fim(100) == CERTO, nome
            t = m.texto()
        tem(t, "interrupções: modo x2APIC", f"processadores: {n} ligados de {n}")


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
    volume.criar(Path(pasta) / "volume.img", *FORMATOS[0], {})
    with Maquina(pasta, com_programas("rastro"), disco_de_arquivos()) as m:
        assert m.esperar_fim(100) == CERTO
        t = m.texto()
    print("   ", re.search(r"\[rastro\] (.*)", t)[1])


def caso_objetos(pasta):
    """Eventos, mutex, semáforos, threads e handles respondem como o Windows respondeu."""
    with Maquina(pasta, com_programas("objetos")) as m:
        assert m.esperar_fim(100) == CERTO
        t = m.texto()
    print("   ", re.search(r"\[objetos\] (.*)", t)[1])


def caso_horario(pasta):
    """Temporizadores avisam na hora, uma vez ou por período, também entre processos."""
    with Maquina(pasta, com_programas("horario")) as m:
        assert m.esperar_fim() == CERTO, m.texto()[-1500:]
        t = m.texto()
    print("   ", *re.findall(r"\[horario\] (.*)", t), sep="\n    ")


def caso_quem(pasta):
    """Quem pode abrir o quê: as decisões são as do Windows, e um programa fraco não alcança o resto."""
    with Maquina(pasta, com_programas("quem")) as m:
        assert m.esperar_fim(100) == CERTO, m.texto()[-1500:]
        t = m.texto()
    print("   ", *re.findall(r"\[quem\] (.*)", t), sep="\n    ")


def caso_sessoes(pasta):
    """Dois usuários em sessões separadas: nenhum alcança o que é do outro, e um sai sem afetar o outro."""
    with Maquina(pasta, com_programas("sessoes", "entrada")) as m:
        assert m.esperar_fim(100) == CERTO, m.texto()[-1500:]
        t = m.texto()
    print("   ", *re.findall(r"\[sessoes\] (.*)", t), sep="\n    ")


def caso_conversa(pasta):
    """Programas isolados trocam mensagens e memória, e um cliente ruim não atrapalha os outros."""
    with Maquina(pasta, com_programas("conversa")) as m:
        assert m.esperar_fim(150) == CERTO, m.texto()[-1500:]
        t = m.texto()
    print("   ", *re.findall(r"\[conversa\] (.*)", t), sep="\n    ")


def caso_registro(pasta):
    """O registro no kernel: chaves, segurança, avisos, transações e pedidos ruins, sem e com disco."""
    for extras in ([], disco_de_arquivos()):
        if extras:
            volume.criar(Path(pasta) / "volume.img", *FORMATOS[0])
        with Maquina(pasta, com_programas("registro"), extras) as m:
            assert m.esperar_fim(150) == CERTO, m.texto()[-1500:]
            t = m.texto()
        achados = re.findall(r"\[registro\] (.*)", t)
        assert achados[-1] == "tudo certo"
        print("    com disco:" if extras else "    sem disco:", *achados[:5], sep="\n      ")


def caso_quedas(pasta):
    """A máquina é morta enquanto o registro muda; o que foi guardado volta, e nada volta pela metade."""
    sorte = random.Random(int(os.environ.get("BASCULANTE_SEMENTE", "7")))
    vezes = int(os.environ.get("BASCULANTE_QUEDAS", "4"))
    for formato in FORMATOS:
        volume.criar(Path(pasta) / "volume.img", *formato)
        passo = 0
        for vez in range(vezes + 1):
            with Maquina(pasta, com_programas("passos"), disco_de_arquivos()) as m:
                m.esperar_condicao(lambda t: t.count("[passos] passo") >= 2, "os primeiros passos")
                if vez == vezes:
                    m.tecla("q")
                    assert m.esperar_fim() == CERTO
                else:
                    time.sleep(sorte.random() * 2)
                    m.processo.kill()
                    m.processo.wait()
                t = m.texto()
            comeco = int(re.search(r"continua do passo (\d+)", t)[1])
            assert comeco >= passo, f"o passo {passo} estava no disco e voltou ao {comeco}"
            passo = max(map(int, re.findall(r"\[passos\] passo (\d+)\n", t)))
        print(f"    {formato[0]}: {vezes} quedas, {passo} passos")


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


def caso_pulso(pasta):
    """Um programa encurta o pulso do relógio só para si, e o pedido acaba com ele."""
    # Como em `inicio`: com o tempo contado por instruções, o computador ocupado não atrasa esperas.
    tempo = [] if HARDWARE else ["-icount", "shift=2,sleep=off"]
    with Maquina(pasta, com_programas("pulso"), tempo) as m:
        assert m.esperar_fim(150) == CERTO, m.texto()[-1500:]
        t = m.texto()
    tem(t, "[pulso] tudo certo")
    print("   ", *re.findall(r"\[pulso\] (.*)", t), sep="\n    ")


def caso_jobs(pasta):
    """Portas de conclusão, avisos e limites de job por memória e tempo, e variáveis por thread."""
    with Maquina(pasta, com_programas("jobs")) as m:
        assert m.esperar_fim(120) == CERTO, m.texto()[-1500:]
        t = m.texto()
    tem(t, "[jobs] tudo certo")
    print("   ", *re.findall(r"\[jobs\] (.*)", t), sep="\n    ")


def caso_real(pasta):
    """Quem está na classe de tempo real só divide o processador com iguais; sem privilégio, não entra."""
    with Maquina(pasta, com_programas("real")) as m:
        assert m.esperar_fim(120) == CERTO, m.texto()[-1500:]
        t = m.texto()
    tem(t, "[real] tudo certo")
    print("   ", *re.findall(r"\[real\] (.*)", t), sep="\n    ")


def caso_varios(pasta):
    """O disco virtio atende vários pedidos juntos, e um que falha não estraga os outros."""
    # Cada bloco de 4 KiB diz o próprio número.
    grande = b"".join(struct.pack("<Q", i) * 512 for i in range(1024))
    onde = Path(pasta) / "volume.img"
    for tipo, ruim in (("virtio", False), ("virtio", True), ("nvme", False)):
        volume.criar(onde, *FORMATOS[0], {"GRANDE.BIN": grande})
        extras = disco_de_arquivos(tipo=tipo)
        if ruim:
            # O setor do meio do bloco 517 sempre falha na leitura; os vizinhos, não.
            setor = onde.read_bytes().index(struct.pack("<Q", 517) * 512) // 512 + 3
            (Path(pasta) / "falhas.txt").write_text(
                f'[inject-error]\nevent = "read_aio"\nerrno = "5"\nsector = "{setor}"\nonce = "off"\n')
            extras = ["-drive", "if=none,id=volume,format=raw,file=blkdebug:falhas.txt:volume.img", *ligar_disco(tipo, "volume")]
        with Maquina(pasta, com_programas("varios"), extras) as m:
            assert m.esperar_fim(120) == CERTO, m.texto()[-1500:]
            t = m.texto()
        visto, juntos, erros = re.search(r"\[varios\] (.*, (\d+) pedidos juntos, (\d+) com erro)", t).groups()
        assert int(erros) == ruim, visto
        # Os outros discos seguem com um por vez.
        assert (int(juntos) >= 8) if tipo == "virtio" else (int(juntos) == 1), visto
        achado = conferir_volume(onde)["GRANDE.BIN"]
        certo = bytearray(grande)
        if not ruim:
            for i in range(0, 1024, 2):
                certo[i * 4096 : i * 4096 + 4096] = struct.pack("<Q", i + 5000) * 512
        assert achado == certo, "o arquivo ficou diferente"
        print(f"    {tipo}: {visto}")


def caso_eventos(pasta):
    """Os acontecimentos do kernel são lidos em ordem, só por quem pode."""
    with Maquina(pasta, com_programas("eventos")) as m:
        assert m.esperar_fim() == CERTO, m.texto()[-1500:]
        print("   ", re.search(r"\[eventos\] (.*)", m.texto())[1])


# Como derrubar o kernel, o código esperado e uma função que precisa aparecer no caminho.
QUEDAS = [
    ("0", 0xE0424153, "provocar"), ("1", 0xC0000005, "provocar"), ("2", 0xC00000FD, "sem_fim"),
    ("3", 0xE0424153, "provocar"), ("4", 0xC000001D, "provocar"),
]


def caso_despejo(pasta):
    """O kernel é derrubado de cinco jeitos; o relatório chega ao volume e o Windows o entende."""
    funcoes = despejo.funcoes((ALVO / "kernel.elf").read_bytes())
    onde = Path(pasta) / "volume.img"
    volume.criar(onde, *FORMATOS[0])
    for i, (tecla, codigo, nome) in enumerate(QUEDAS):
        tipo = ["virtio", "nvme", "sata"][i % 3]
        extras = disco_de_arquivos() + disco_de_troca(pasta, "driver=file,node-name=troca,filename=troca.img", tipo)
        for apertar in (tecla, "n"):
            with Maquina(pasta, com_programas("cair"), extras) as m:
                m.esperar_texto("[cair] esperando tecla")
                m.tecla(apertar)
                assert m.esperar_fim() == (CERTO if apertar == "n" else ERRADO)
                t = m.texto()
            if apertar != "n":
                tem(t, "relatório da falha guardado")
        tem(t, "está em \\despejo.dmp")
        b = conferir_volume(onde)["despejo.dmp"]
        guardar = os.environ.get("BASCULANTE_GUARDAR")
        if guardar:
            (Path(guardar) / f"despejo-{i}.dmp").write_bytes(b)
        d = despejo.ler(b)
        assert d["codigo"] == codigo, hex(d["codigo"])
        assert abs(d["hora"] - time.time()) < 26 * 3600, d["hora"]
        caminho = [nome for _, nome in despejo.caminho(d, funcoes)]
        assert any(nome in c for c in caminho), caminho
        if tecla != "2":
            assert any("chamadas" in c for c in caminho), caminho
        assert any(e[1] == 8 and e[4:] == (0x1234, 0x5678) for e in d["eventos"]), "sem a nota do programa"
        assert d["eventos"][-1][1] == 6 and "[cair] esperando tecla" in d["texto"]
        if codigo == 0xC0000005:
            assert d["acesso"] == (1, 0xFFFF_FFFF_0000_0000), d["acesso"]
        if os.name == "nt":
            subprocess.run([sys.executable, "-B", RAIZ / "testes/dbghelp.py", "-"], input=b, check=True)
        print(f"    {codigo:#x} por {tipo}: {len(b)} bytes, {len(caminho)} passos no caminho")


def ligar_disco(tipo, nome):
    """Opções do QEMU para um disco já descrito com `nome`."""
    return ["-device", {
        "virtio": f"virtio-blk-pci,drive={nome}",
        "nvme": f"nvme,serial={nome},drive={nome}",
        "sata": f"ide-hd,bus=ide.2,drive={nome}",
    }[tipo]]


def disco_de_troca(pasta, opcoes, tipo="virtio"):
    with open(Path(pasta) / "troca.img", "wb") as f:
        f.write(b"BASCULANTE TROCA")
        f.truncate(96 << 20)
    disco = ligar_disco(tipo, "troca")
    if tipo != "nvme":
        disco[1] += ",rerror=report"
    return ["-blockdev", opcoes, *disco]


def caso_troca_ruim(pasta, tipo="virtio"):
    """O disco não devolve uma página: só um programa morre."""
    # Cada página ocupa 8 setores; este é o começo da página 1000 do disco.
    extras = disco_de_troca(
        pasta,
        "driver=blkdebug,node-name=troca,image.driver=file,image.filename=troca.img,"
        "inject-error.0.event=none,inject-error.0.iotype=read,inject-error.0.sector=8000,inject-error.0.once=on",
        tipo,
    )
    with Maquina(pasta, com_programas("troca"), extras) as m:
        assert m.esperar_fim(240) == CERTO
        t = m.texto()
    tem(t, "o disco falhou no lugar 1000", "encerrado: 0xc0000017", "o outro terminou certo")


def caso_troca(pasta, tipo="virtio"):
    """Dois processos usam mais memória do que existe; as páginas vão ao disco e voltam iguais."""
    extras = disco_de_troca(pasta, "driver=file,node-name=troca,filename=troca.img", tipo)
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


class Luzes:
    """Luzes do teclado, como o QEMU as mostra a quem vê a máquina de fora (protocolo VNC)."""

    def __init__(self, porta):
        self.acesas = None
        self.s = socket.create_connection(("127.0.0.1", porta), 10)
        self.ler(12)
        self.s.sendall(b"RFB 003.008\n")
        self.ler(self.ler(1)[0])
        self.s.sendall(b"\x01")
        assert self.ler(4) == bytes(4)
        self.s.sendall(b"\x01")
        nome = struct.unpack(">20xI", self.ler(24))[0]
        self.ler(nome)
        # Só interessa o aviso das luzes.
        self.s.sendall(struct.pack(">BxHi", 2, 1, -261))
        self.s.settimeout(None)
        threading.Thread(target=self.ouvir, daemon=True).start()

    def ler(self, n):
        b = b""
        while len(b) < n:
            b += (parte := self.s.recv(n - len(b)))
            if not parte:
                raise ConnectionError("o QEMU fechou a conversa")
        return b

    def ouvir(self):
        try:
            while True:
                tipo, itens = struct.unpack(">BxH", self.ler(4))
                assert tipo == 0, tipo
                for _ in range(itens):
                    assert struct.unpack(">8xi", self.ler(12))[0] == -261
                    self.acesas = self.ler(1)[0]
        except OSError:
            pass


def caso_teclas(pasta):
    """Teclado brasileiro, com acentos e AltGr; trava numérica e luzes, em teclado PS/2 e USB."""
    with socket.create_server(("127.0.0.1", 0)) as s:
        porta = s.getsockname()[1]
    def conferir_travas(m, nome):
        luzes = Luzes(porta)
        m.tecla("kp_7")
        for tecla, bits in (("num_lock", 2), ("caps_lock", 6), ("scroll_lock", 7), ("caps_lock", 3), ("scroll_lock", 2)):
            m.tecla(tecla)
            m.esperar_condicao(lambda t: re.findall(r"travas (\d+)", t)[-1:] == [str(bits)], f"travas em {bits}")
            aguardar(lambda: luzes.acesas == bits, 5, f"as luzes deveriam ser {bits}", lambda: str(luzes.acesas))
        m.tecla("kp_7")
        m.esperar_texto(f"[{nome}] leu 7\n")
        assert m.texto().count("leu 7") == 1, "sem a trava, o 7 do teclado numérico não é letra"
    with Maquina(pasta, com_programas("teclas"), ["-vnc", f"127.0.0.1:{porta - 5900}"]) as m:
        m.esperar_texto("[teclas] digite")
        for t in (
            "a", "semicolon", "apostrophe", "a", "o", "ro", "shift ro", "bracket_left", "e", "bracket_left", "t",
            "shift apostrophe", "shift o", "alt_r 2", "alt_r c", "kp_comma", "less", "shift 6", "spc", "ret",
        ):
            m.tecla(*t.split())
            time.sleep(0.15)
        m.esperar_texto("[teclas] agora a americana")
        m.tecla("semicolon")
        m.esperar_texto("[teclas] agora as travas")
        conferir_travas(m, "teclas")
        m.tecla("ret")
        assert m.esperar_fim() == CERTO, m.texto()[-1500:]
        tem(m.texto(), "[teclas] leu <ação/?é´tÔ²₢.\\¨>")
    # Sem o controlador antigo, as luzes são do teclado USB.
    with Maquina(pasta, com_programas("teclas"), [*USB, "-vnc", f"127.0.0.1:{porta - 5900}"]) as m:
        m.esperar_condicao(lambda t: "[teclas] digite" in t and "USB: teclado" in t, "teclado USB")
        m.tecla("ret")
        m.esperar_texto("[teclas] agora a americana")
        m.tecla("semicolon")
        m.esperar_texto("[teclas] agora as travas")
        conferir_travas(m, "teclas")
        m.tecla("ret")
        assert m.esperar_fim() == CERTO, m.texto()[-1500:]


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


FORMATOS = [("fat32", 64, 1), ("exfat", 64, 8)]


def disco_de_arquivos(nome="volume.img", opcoes="", tipo="virtio"):
    return ["-drive", f"if=none,id=volume,format=raw,file={nome}{opcoes}", *ligar_disco(tipo, "volume")]


def guardar_imagem(onde, nome):
    """Com BASCULANTE_GUARDAR=pasta, deixa lá uma cópia para olhar com outras ferramentas."""
    if pasta := os.environ.get("BASCULANTE_GUARDAR"):
        (Path(pasta) / nome).write_bytes(Path(onde).read_bytes())


def conferir_volume(onde, inteiro=True):
    return volume.conferir(Path(onde).read_bytes(), inteiro)


def caso_arquivos(pasta, tipo="virtio", formatos=FORMATOS):
    """Milhares de operações com arquivos, em FAT32 e exFAT, dão as respostas do Windows."""
    for formato in formatos:
        onde = Path(pasta) / "volume.img"
        volume.criar(onde, *formato, {"FICA.BIN": bytes(range(256)) * 9})
        with Maquina(pasta, com_programas("arquivos"), disco_de_arquivos(tipo=tipo)) as m:
            assert m.esperar_fim(150) == CERTO, formato
            t = m.texto()
        guardar_imagem(onde, f"{formato[0]}-arquivos.img")
        # O programa esvazia o disco entre as sequências; no fim não sobra nada.
        assert conferir_volume(onde) == {}, conferir_volume(onde).keys()
        print("   ", formato[0], re.search(r"\[arquivos\] (.*)", t)[1])


def caso_imagem(pasta, tipo="virtio"):
    """Um arquivo de programa na memória dá as respostas do Windows."""
    for formato in FORMATOS:
        volume.criar(Path(pasta) / "volume.img", *formato, {})
        with Maquina(pasta, com_programas("imagem"), disco_de_arquivos(tipo=tipo)) as m:
            assert m.esperar_fim(100) == CERTO, m.texto()[-1500:]
            t = m.texto()
        print("   ", formato[0], re.search(r"\[imagem\] (.*)", t)[1])


def caso_mapas(pasta, tipo="virtio"):
    """Seções ligadas a arquivos dão as respostas do Windows, e o arquivo fica com o que elas mudaram."""
    for formato in FORMATOS:
        onde = Path(pasta) / "volume.img"
        volume.criar(onde, *formato, {})
        with Maquina(pasta, com_programas("mapas"), disco_de_arquivos(tipo=tipo)) as m:
            assert m.esperar_fim(150) == CERTO, m.texto()[-1500:]
            t = m.texto()
        achado = conferir_volume(onde)["x.bin"]
        assert achado == bytes(i * 3 % 256 for i in range(5000))
        print("   ", formato[0], *re.findall(r"\[mapas\] (.*)", t), sep="\n    ")


def caso_demanda(pasta):
    """Páginas de arquivo vêm só quando usadas: um arquivo maior que a memória, e um disco que falha."""
    # Cada página do arquivo começa com o número dela.
    grande = b"".join(struct.pack("<Q", i) * 512 for i in range(512))
    for formato in [("fat32", 192, 4), ("exfat", 192, 8)]:
        onde = Path(pasta) / "volume.img"
        volume.criar(onde, *formato, {"GRANDE.BIN": grande})
        # A página 99 nunca vem.
        setor = onde.read_bytes().index(struct.pack("<Q", 99) * 512) // 512
        extras = [
            "-blockdev",
            "driver=blkdebug,node-name=volume,image.driver=file,image.filename=volume.img,"
            f"inject-error.0.event=none,inject-error.0.iotype=read,inject-error.0.sector={setor},inject-error.0.once=off",
            "-device", "virtio-blk-pci,drive=volume,rerror=report",
        ]
        with Maquina(pasta, com_programas("demanda"), extras) as m:
            assert m.esperar_fim(400) == CERTO, m.texto()[-1500:]
            t = m.texto()
        tem(t, "encerrado: 0xc0000006")
        achados = conferir_volume(onde)
        assert achados["GRANDE.BIN"] == grande
        g = achados["g.bin"]
        assert len(g) % 4096 == 0 and all(
            g[i:i + 8] == struct.pack("<Q", i // 4096 * 0x10001 + 7) for i in range(0, len(g), 4096))
        print("   ", formato[0], *re.findall(r"\[demanda\] (.*)", t), sep="\n    ")


def caso_cancelar(pasta):
    """Leituras sem espera, canceladas de todos os jeitos em um disco lento, não deixam nada."""
    grande = b"".join(struct.pack("<Q", i) * 512 for i in range(4096))
    for formato in FORMATOS:
        volume.criar(Path(pasta) / "volume.img", *formato, {"GRANDE.BIN": grande})
        # O processador imitado demora mais entre pedir e cancelar, e a leitura não pode acabar antes.
        taxa = 4 << 20 if HARDWARE else 2 << 20
        lento = disco_de_arquivos(opcoes=f",throttling.bps-read={taxa}")
        with Maquina(pasta, com_programas("cancelar"), lento) as m:
            assert m.esperar_fim(150) == CERTO, formato
            t = m.texto()
        achados = conferir_volume(Path(pasta) / "volume.img")
        # O firmware guarda as variáveis dele no primeiro volume FAT que acha.
        achados.pop("NvVars", None)
        assert achados == {"GRANDE.BIN": grande}, {k: v and (len(v), v[:9]) for k, v in achados.items()}
        print("   ", formato[0], re.search(r"\[espera\] (.*)", t)[1])


def conferir_passos(achados):
    """O que `usuario/src/bin/guarda.rs` promete, em qualquer instante. Devolve o último passo."""
    e = achados.get("estado.txt")
    if e is None:
        return 0
    feito = struct.unpack_from("<Q", e)[0]
    assert e == struct.pack("<Q", feito) * 375, "estado estragado"
    for p in range(max(1, feito - 22), feito + 1):
        n = p * 7919 % 40_000 + 1
        certo = bytes((p * 31 + i * 7 + i // 251) & 255 for i in range(n))
        assert achados.get(f"passos\\Passo número {p:06}.dados") == certo, f"passo {p}, com o estado em {feito}"
    return feito


def caso_desligar(pasta, tipo="virtio", formatos=FORMATOS):
    """A máquina é morta no meio das gravações, várias vezes; nada do que foi guardado se perde."""
    sorte = random.Random(int(os.environ.get("BASCULANTE_SEMENTE", "7")))
    vezes = int(os.environ.get("BASCULANTE_QUEDAS", "4"))
    onde = Path(pasta) / "volume.img"
    for formato in formatos:
        volume.criar(onde, *formato)
        passo, consertos = 0, 0
        for vez in range(vezes + 1):
            with Maquina(pasta, com_programas("guarda"), disco_de_arquivos(tipo=tipo)) as m:
                m.esperar_condicao(lambda t: t.count("[guarda] passo") >= 2, "os primeiros passos")
                if vez == vezes:
                    m.tecla("q")
                    assert m.esperar_fim() == CERTO
                else:
                    time.sleep(sorte.random() * 2)
                    m.processo.kill()
                    m.processo.wait()
                t = m.texto()
            comeco = int(re.search(r"continua do passo (\d+)", t)[1])
            assert comeco >= passo, f"o passo {passo} estava no disco e voltou ao {comeco}"
            passo = max(map(int, re.findall(r"\[guarda\] passo (\d+)\n", t)))
            consertos += "volume consertado" in t
            assert conferir_passos(conferir_volume(onde, inteiro=vez == vezes)) >= passo
        guardar_imagem(onde, f"{formato[0]}.img")
        print(f"    {formato[0]}: {vezes} quedas, {passo} passos, {consertos} consertos")


def caso_energia(pasta):
    """Refaz o disco como ficaria se a energia acabasse em qualquer ponto das gravações do kernel.

    O QEMU anota tudo o que o kernel grava e cada ordem de guardar. O que veio depois da última
    ordem pode ter chegado ou não, em qualquer mistura."""
    sorte = random.Random(int(os.environ.get("BASCULANTE_SEMENTE", "7")))
    cortes = int(os.environ.get("BASCULANTE_CORTES", "60"))
    onde, registro = Path(pasta) / "volume.img", Path(pasta) / "registro.bin"
    for formato in FORMATOS:
        volume.criar(onde, *formato)
        antes = onde.read_bytes()
        registro.write_bytes(b"")
        extras = [
            "-blockdev", "driver=file,node-name=dados,filename=volume.img",
            "-blockdev", "driver=file,node-name=anotar,filename=registro.bin",
            "-blockdev", "driver=blklogwrites,node-name=volume,file=dados,log=anotar",
            "-device", "virtio-blk-pci,drive=volume",
        ]
        with Maquina(pasta, com_programas("guarda"), extras) as m:
            m.esperar_condicao(lambda t: t.count("[guarda] passo") >= 40, "40 passos")
            m.tecla("q")
            assert m.esperar_fim() == CERTO
        r = registro.read_bytes()
        marca, _, quantos, setor = struct.unpack_from("<QQQI", r)
        assert marca == 0x6A736677736872 and setor == 512
        gravacoes, p = [], 512
        for _ in range(quantos):
            em, n, sinais, _ = struct.unpack_from("<QQQQ", r, p)
            p += 512
            if sinais & 1:
                gravacoes.append(None)
            if n:
                gravacoes.append((em * 512, r[p : p + n * 512]))
                p += n * 512
        refeito = bytearray(antes)
        for x in filter(None, gravacoes):
            refeito[x[0] : x[0] + len(x[1])] = x[1]
        assert refeito == onde.read_bytes(), "o registro não refaz o disco"
        conferir_passos(volume.conferir(bytes(refeito)))
        # Antes de o kernel começar, o firmware grava as variáveis dele no volume FAT, sem ordem
        # nenhuma. Essa parte não é nossa: os cortes começam na primeira pasta que o kernel cria.
        nomes = b"PASSOS     ", "passos".encode("utf-16-le")
        comeco = next(i for i, x in enumerate(gravacoes) if x and any(n in x[1] for n in nomes))
        firme = [x for x in gravacoes[:comeco] if x]
        pontos = sorted(sorte.sample(range(comeco, len(gravacoes)), min(cortes, len(gravacoes) - comeco)))
        disco_firme, soltas, feitos, passos = bytearray(antes), [], comeco, []
        for em, b in firme:
            disco_firme[em : em + len(b)] = b
        for corte in pontos:
            for x in gravacoes[feitos:corte]:
                if x is None:
                    for em, b in soltas:
                        disco_firme[em : em + len(b)] = b
                    soltas = []
                else:
                    soltas.append(x)
            feitos = corte
            d = bytearray(disco_firme)
            for em, b in soltas:
                # Cada setor chega inteiro ou não chega.
                modo = sorte.random()
                for i in range(0, len(b), 512):
                    if modo < 0.3 or (modo < 0.8 and sorte.random() < 0.5):
                        d[em + i : em + i + 512] = b[i : i + 512]
            try:
                passos.append(conferir_passos(volume.conferir(bytes(d), inteiro=False)))
                if len(passos) % 5 == 0:
                    # O conserto do kernel, rodando aqui mesmo, deixa o volume sem defeito nenhum.
                    onde.write_bytes(d)
                    subprocess.run([VOLUME, "consertar", onde], check=True, stdout=subprocess.DEVNULL)
                    assert conferir_passos(conferir_volume(onde)) == passos[-1], "o conserto perdeu um passo"
                    guardar_imagem(onde, f"{formato[0]}-corte{len(passos)}.img")
            except AssertionError:
                onde.write_bytes(d)
                guardar_imagem(onde, f"ruim-{formato[0]}.img")
                raise
            assert passos == sorted(passos), "um passo guardado sumiu"
        # O kernel conserta um destes discos e segue dele.
        onde.write_bytes(d)
        with Maquina(pasta, com_programas("guarda"), disco_de_arquivos()) as m:
            m.esperar_texto("[guarda] passo")
            m.tecla("q")
            assert m.esperar_fim() == CERTO
        conferir_passos(conferir_volume(onde))
        ordens = gravacoes.count(None)
        print(f"    {formato[0]}: {len(pontos)} cortes em {len(gravacoes) - ordens} gravações e {ordens} ordens; passos de {passos[0]} a {passos[-1]}")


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


def estrear_disco(pasta, tipo, extras=()):
    """Um disco com a marca de teste é lido e gravado. Devolve o texto do kernel."""
    segundo = os.urandom(512)
    marca = b"BASCULANTE DISCO DE TESTE".ljust(512, b"\0")
    onde = Path(pasta) / "dados.img"
    onde.write_bytes((marca + segundo).ljust(1 << 20, b"\0"))
    drive = ["-drive", "if=none,id=dados,format=raw,file=dados.img"]
    with Maquina(pasta, disco(config()), [*drive, *ligar_disco(tipo, "dados"), *extras]) as m:
        assert m.esperar_fim() == CERTO, m.texto()[-800:]
        t = m.texto()
    tem(t, "disco: 2048 setores", "leitura e gravação certas")
    assert int(re.search(r"certas, (\d+) interrup", t)[1]) >= 5, "o disco não interrompeu"
    dados = onde.read_bytes()
    assert dados[:512] == marca and dados[512:1024] == segundo == dados[1024:1536]
    assert not any(dados[1536:]), "gravou onde não devia"
    return t


def caso_nvme(pasta):
    """Disco NVMe: teste, arquivos, quedas, troca de memória e erro de leitura."""
    estrear_disco(pasta, "nvme")
    # Setores de 4096 bytes ainda não são aceitos: o disco é recusado e o resto segue.
    (Path(pasta) / "outro.img").write_bytes(bytes(1 << 20))
    outro = ["-drive", "if=none,id=outro,format=raw,file=outro.img"]
    outro += ["-device", "nvme,serial=outro,drive=outro,logical_block_size=4096,physical_block_size=4096"]
    with Maquina(pasta, disco(config(opcoes="")), outro) as m:
        m.esperar_texto("Pronto.")
        tem(m.texto(), "nenhum espaço NVMe com setores de 512 bytes")
    provar_disco(pasta, "nvme")


def caso_sata(pasta):
    """Disco SATA por AHCI: as mesmas provas do NVMe, com o disco do boot ao lado."""
    t = estrear_disco(pasta, "sata")
    assert t.count("(SATA)") == 2, "o disco do boot também é SATA"
    provar_disco(pasta, "sata")


def provar_disco(pasta, tipo):
    caso_arquivos(pasta, tipo, FORMATOS[:1])
    caso_desligar(pasta, tipo, FORMATOS[1:])
    caso_troca(pasta, tipo)
    caso_troca_ruim(pasta, tipo)


# Só USB: sem o controlador antigo de teclado e mouse. O teclado fica atrás de um hub.
USB = [
    "-machine", "i8042=off", "-device", "qemu-xhci,id=usb",
    "-device", "usb-hub,bus=usb.0,port=1", "-device", "usb-kbd,bus=usb.0,port=1.3",
    "-device", "usb-mouse,bus=usb.0,port=2",
]


def com_particao(onde, inicio=2048):
    """Põe na frente do volume uma tabela com uma partição, como nos pendrives."""
    b = onde.read_bytes()
    item = struct.pack("<B3xB3xII", 0, 0x0C, inicio, len(b) // 512)
    onde.write_bytes((bytes(446) + item + bytes(48) + b"\x55\xaa").ljust(inicio * 512, b"\0") + b)
    return inicio * 512


def caso_usb(pasta):
    """Teclado atrás de um hub, mouse e disco USB, ligado e retirado com tudo rodando."""
    onde = Path(pasta) / "pendrive.img"
    volume.criar(onde, "fat32", 64, 1, {"OLA.TXT": b"ola do pendrive"})
    antes = com_particao(onde)
    tabela = onde.read_bytes()[:antes]
    extras = [*USB, "-blockdev", "driver=file,node-name=pendrive,filename=pendrive.img"]
    with Maquina(pasta, com_programas("usb"), extras) as m:
        def ligar(porta="3"):
            m.controle("device_add", driver="usb-storage", id="pendrive", drive="pendrive", bus="usb.0", port=porta)

        def retirar(limite=20):
            m.controle("device_del", id="pendrive")
            fim = time.monotonic() + limite
            while any(d["name"] == "pendrive" for d in m.controle("qom-list", path="/machine/peripheral")):
                assert time.monotonic() < fim, "o QEMU não retirou o disco"
                time.sleep(0.05)

        m.esperar_condicao(lambda t: "[usb] digite" in t and "USB: teclado" in t and "USB: mouse" in t, "aparelhos USB")
        for teclas in (["a"], ["shift", "b"], ["1"], ["b"]):
            m.tecla(*teclas)
        m.esperar_texto("[usb] segure")
        segurar = lambda baixo: m.controle("input-send-event", events=[
            {"type": "key", "data": {"down": baixo, "key": {"type": "qcode", "data": "z"}}}])
        segurar(True)
        m.esperar_texto("[usb] solte")
        segurar(False)
        m.esperar_texto("[usb] mexa o mouse")
        m.mouse(x=40, y=25)
        for botao in ("wheel-up", "wheel-up", "wheel-up", "wheel-down"):
            time.sleep(0.1)
            m.mouse(botao=botao)
            m.controle("input-send-event", events=[{"type": "btn", "data": {"down": False, "button": botao}}])
        m.mouse(botao="left")
        m.esperar_texto("[usb] ligue o disco")
        ligar()
        m.esperar_texto("[usb] retire o disco")
        retirar()
        m.esperar_texto("[usb] ligue de novo")
        ligar()
        for i in range(6):
            m.esperar_texto(f"[usb] troca {i}")
            if i == 0:
                retirar()
            # Direto no controlador ou atrás do hub.
            ligar("3" if i % 2 else "1.2")
            m.esperar_texto(f"[usb] tire {i}")
            retirar()
        assert m.esperar_fim() == CERTO, m.texto()[-1500:]
        t = m.texto()
    b = onde.read_bytes()
    assert b[:antes] == tabela, "gravou fora da partição"
    onde.write_bytes(b[antes:])
    achados = conferir_volume(onde)
    assert set(achados) == {"OLA.TXT", "pasta", "pasta\\outro.bin"}, achados.keys()
    print("   ", t.count("volume FAT32 em D:"), "ligações,", re.search(r"\[usb\] (teclado.*)", t)[1])


def caso_usb_ruim(pasta):
    """Outro modelo de controlador, disco que falha uma leitura e ponteiro que diz o lugar."""
    onde = Path(pasta) / "pendrive.img"
    # Sem partições. Cada bloco de 4 KiB tem o número dele.
    volume.criar(onde, "fat32", 64, 1, {"GRANDE.BIN": b"".join(struct.pack("<Q", i) * 512 for i in range(256))})
    setor = onde.read_bytes().index(struct.pack("<Q", 99) * 512) // 512
    extras = [
        "-machine", "i8042=off", "-device", "nec-usb-xhci,id=usb", "-device", "usb-kbd", "-device", "usb-tablet",
        "-blockdev",
        "driver=blkdebug,node-name=pendrive,image.driver=file,image.filename=pendrive.img,"
        f"inject-error.0.event=none,inject-error.0.iotype=read,inject-error.0.sector={setor},inject-error.0.once=on",
        "-device", "usb-storage,drive=pendrive,rerror=report",
    ]
    with Maquina(pasta, com_programas("usb"), extras) as m:
        m.esperar_condicao(lambda t: "[usb] digite" in t and "em D:" in t and "USB: mouse" in t, "aparelhos USB")
        m.tecla("x")
        m.esperar_texto("[usb] aponte")
        m.controle("input-send-event", events=[
            {"type": "abs", "data": {"axis": e, "value": v}} for e, v in (("x", 0x2000), ("y", 0x4000))])
        assert m.esperar_fim() == CERTO, m.texto()[-1500:]
        tem(m.texto(), "o disco informou erro", "[usb] erros e mesa certos")


def caso_botao(pasta):
    """Desligar, reiniciar, suspender e o botão de energia, sem perder o que faltava gravar."""
    onde = Path(pasta) / "volume.img"
    volume.criar(onde, *FORMATOS[0])

    def ligar(tecla):
        m = Maquina(pasta, com_programas("botao"), disco_de_arquivos())
        try:
            m.esperar_texto("[botao] escolha")
            m.tecla(tecla)
        except BaseException:
            m.__exit__()
            raise
        return m

    def acabou(m, motivo):
        assert m.esperar_fim(20) == 0, m.texto()[-800:]
        fim = time.monotonic() + 5
        while not (r := [a["data"]["reason"] for a in m.avisos if a["event"] == "SHUTDOWN"]):
            assert time.monotonic() < fim, "o QEMU não disse por que acabou"
            time.sleep(0.05)
        assert r == [motivo], r

    for tecla, motivo in (("d", "guest-shutdown"), ("r", "guest-reset"), ("b", "guest-shutdown")):
        with ligar(tecla) as m:
            if tecla == "b":
                m.esperar_texto("[botao] aperte")
                m.controle("system_powerdown")
            acabou(m, motivo)
        assert conferir_volume(onde)[f"{tecla}.bin"] == b"\x5a" * 100_000, tecla
    with ligar("p") as m:
        for i in ("0", "1", "para desligar"):
            m.esperar_texto(f"[botao] aperte {i}")
            m.controle("system_powerdown")
        acabou(m, "guest-shutdown")
    with ligar("s") as m:
        for i in range(3):
            m.esperar_condicao(lambda t: t.count("energia: suspenso") == i + 1, "suspenso")
            time.sleep(1)
            assert not any(m.foto()[2]), "a tela não apagou"
            assert f"voltou {i}" not in m.texto(), "voltou sozinho"
            # Tecla ou botão.
            if i == 1:
                m.controle("system_powerdown")
            else:
                m.tecla("k")
            m.esperar_texto(f"[botao] voltou {i}")
            assert m.foto()[2].count(b"\xe8\xee\xf4") > 1000, "a tela não voltou"
        assert m.esperar_fim() == CERTO, m.texto()[-800:]
        esperas = [int(x) for x in re.findall(r"voltou \d depois de (\d+) ms", m.texto())]
        assert min(esperas) >= 1000, esperas
    print("    três formas de acabar, botão com e sem dono, três suspensões de", esperas, "ms")


def caso_ntfs(pasta):
    """Lê volumes NTFS feitos pelo ntfs-3g, em um disco USB e em um disco comum, e grava neles."""
    origem = os.environ.get("BASCULANTE_NTFS")
    if not origem:
        print("    PULADO: faça os discos com testes/ntfs.sh e diga a pasta em BASCULANTE_NTFS")
        return
    for grupo, extras in ((4096, [*USB, "-device", "usb-storage,drive=volume,bus=usb.0,port=3"]), (512, ligar_disco("virtio", "volume"))):
        onde = Path(pasta) / "volume.img"
        onde.write_bytes((Path(origem) / f"ntfs-{grupo}.img").read_bytes())
        achados, _ = ntfs.extrair(onde)
        soma = 0
        for caminho, b in achados.items():
            if b is not None:
                s = 0xCBF29CE484222325
                for x in b"\\" + caminho.replace("/", "\\").encode() + b:
                    s = (s ^ x) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
                soma += s
        disco = ["-drive", "if=none,id=volume,format=raw,file=volume.img"]
        with Maquina(pasta, com_programas("ntfs"), disco + extras) as m:
            assert m.esperar_fim(200) == CERTO, m.texto()[-1500:]
            t = m.texto()
        tem(t, "volume NTFS", "[ntfs] gravação certa")
        arquivos = [b for b in achados.values() if b is not None]
        certo = f"{len(arquivos)} arquivos, {len(achados) - len(arquivos) - 1} pastas, {sum(map(len, arquivos))} bytes, soma {soma % 2**64:016x}"
        tem(t, "[ntfs] " + certo)
        depois, _ = ntfs.extrair(onde)
        letra = "D" if grupo == 4096 else "C"
        novos = {"nova": None, "nova/grande.bin": b"".join(bytes([i + 1]) * 100_000 for i in range(10))}
        novos |= {f"nova/fica {i:03}.txt": f"{letra}:\\nova\\sai {i:03}.txt".encode() for i in range(300)}
        # O registro do sistema fica na raiz do primeiro volume.
        sobra = {c for c in depois if c.startswith("registro.")}
        assert {c: b for c, b in depois.items() if c not in sobra} == achados | novos, "o volume não ficou como devia"
        guardar_imagem(onde, f"ntfs-qemu-{grupo}.img")
        print(f"    grupos de {grupo}: {certo}")


def disco_ntfs(pasta, grupo=512):
    """Copia um disco NTFS de `testes/ntfs.sh` e o liga como C:. `None` se não há."""
    origem = os.environ.get("BASCULANTE_NTFS")
    if not origem:
        print("    PULADO: faça os discos com testes/ntfs.sh e diga a pasta em BASCULANTE_NTFS")
        return None
    (Path(pasta) / "volume.img").write_bytes((Path(origem) / f"ntfs-{grupo}.img").read_bytes())
    return disco_de_arquivos()


def caso_usuarios(pasta):
    """Dois usuários com arquivos em um volume NTFS: um não lê, muda nem lista o que é do outro."""
    if not (extras := disco_ntfs(pasta)):
        return
    with Maquina(pasta, com_programas("sessoes"), extras) as m:
        assert m.esperar_fim(150) == CERTO, m.texto()[-1500:]
        t = m.texto()
    tem(t, "volume NTFS", "os arquivos de um ficaram fora do alcance do outro")
    print("   ", *re.findall(r"\[sessoes\] (.*)", t), sep="\n    ")


def caso_quedas_ntfs(pasta):
    """A máquina é morta enquanto grava em NTFS; o que foi guardado volta e o resto do disco não muda."""
    if not (extras := disco_ntfs(pasta)):
        return
    onde = Path(pasta) / "volume.img"
    antes, _ = ntfs.extrair(onde)
    sorte = random.Random(int(os.environ.get("BASCULANTE_SEMENTE", "7")))
    vezes = int(os.environ.get("BASCULANTE_QUEDAS", "4"))
    passo = 0
    for vez in range(vezes + 1):
        with Maquina(pasta, com_programas("passos"), extras) as m:
            m.esperar_condicao(lambda t: t.count("[passos] passo") >= 2, "os primeiros passos")
            if vez == vezes:
                m.tecla("q")
                assert m.esperar_fim() == CERTO
            else:
                time.sleep(sorte.random() * 2)
                m.processo.kill()
                m.processo.wait()
            t = m.texto()
        comeco = int(re.search(r"continua do passo (\d+)", t)[1])
        assert comeco >= passo, f"o passo {passo} estava no disco e voltou ao {comeco}"
        passo = max(map(int, re.findall(r"\[passos\] passo (\d+)\n", t)))
    depois, _ = ntfs.extrair(onde)
    assert {c: b for c, b in depois.items() if not c.startswith("registro.")} == antes, "outros arquivos mudaram"
    guardar_imagem(onde, "ntfs-quedas.img")
    print(f"    {vezes} quedas, {passo} passos")


PLACAS_DE_REDE = ["virtio-net-pci", "e1000e", "e1000"]


def caso_rede(pasta):
    """Cada placa se configura sozinha, baixa uma página, perde o cabo e volta."""
    pagina = b"HTTP/1.0 200 OK\r\n\r\n" + os.urandom(300_000)
    soma = 0
    for x in pagina:
        soma = (soma * 31 + x) & 0xFFFFFFFFFFFFFFFF

    def atender(s):
        while True:
            try:
                c, _ = s.accept()
            except OSError:
                return
            with c:
                c.settimeout(20)
                b = b""
                while not b.endswith(b"\r\n\r\n") and (p := c.recv(4096)):
                    b += p
                if b:
                    c.sendall(pagina)

    for placa in PLACAS_DE_REDE:
        with socket.create_server(("127.0.0.1", 47123)) as s:
            threading.Thread(target=atender, args=(s,), daemon=True).start()
            # O programa só fala com 10.0.2.2, que é este computador: nada vai para fora.
            extras = ["-netdev", "user,id=fio", "-device", f"{placa},netdev=fio,id=placa"]
            sub = Path(pasta) / placa
            sub.mkdir()
            with Maquina(sub, com_programas("rede"), extras) as m:
                m.esperar_texto("pode tirar o cabo", 120)
                m.controle("set_link", name="placa", up=False)
                m.esperar_texto("pode ligar o cabo", 60)
                m.controle("set_link", name="placa", up=True)
                assert m.esperar_fim(120) == CERTO, m.texto()[-1500:]
                t = m.texto()
        tem(t, "conversa consigo certa, 0 soquetes", f"baixou {len(pagina)} bytes, soma {soma}", "[rede] certo", "cabo retirado")
        print(f"    {placa}: " + ", ".join(re.findall(r"configurada em \d+ ms", t)))


def caso_rede_linux(pasta):
    """Conversa com o TCP/IP do Linux, no WSL, com e sem perda (BASCULANTE_LINUX diz qual)."""
    linux = os.environ.get("BASCULANTE_LINUX")
    if not linux:
        print("    pulado: defina BASCULANTE_LINUX com o nome de uma distribuição do WSL")
        return
    programa = subprocess.run(
        ["wsl", "-d", linux, "-u", "root", "-e", "wslpath", "-a", str(Path(__file__).with_name("linux.py")).replace("\\", "/")],
        capture_output=True, timeout=90, check=True,
    ).stdout.decode().strip()
    perdas = [float(x) for x in os.environ.get("BASCULANTE_PERDA", "0 3").split()]
    for perda in perdas:
        for placa in PLACAS_DE_REDE[:2]:
            com_linux(Path(pasta) / f"{placa}-{perda}", linux, programa, placa, perda)


def com_linux(pasta, linux, programa, placa, perda):
    pasta.mkdir()
    recados = open(pasta / "linux.txt", "wb")
    outro = subprocess.Popen(
        ["wsl", "-d", linux, "-u", "root", "-e", "unshare", "-n", "python3", "-B", programa, str(perda), "77"],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=recados, bufsize=0,
    )
    try:
        ouvir = lambda: (pasta / "linux.txt").read_text("utf-8", "replace")
        aguardar(lambda: "linux: pronto" in ouvir(), 60, "o Linux não ficou pronto", ouvir)
        with socket.create_server(("127.0.0.1", 0)) as s:
            fio = f"stream,id=fio,server=off,addr.type=inet,addr.host=127.0.0.1,addr.port={s.getsockname()[1]}"
            # Com BASCULANTE_GUARDAR, o tráfego fica gravado lá.
            copia = os.environ.get("BASCULANTE_GUARDAR")
            gravar = ["-object", f"filter-dump,id=copia,netdev=fio,file={Path(copia).as_posix()}/{pasta.name}.pcap"] if copia else []
            with Maquina(pasta, com_programas("rede"), ["-netdev", fio, "-device", f"{placa},netdev=fio", *gravar]) as m:
                s.settimeout(30)
                c, _ = s.accept()
                c.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
                trava = threading.Lock()

                def ida():
                    # Quadros inteiros, para o recado não cair no meio de um.
                    f = c.makefile("rb")
                    try:
                        while len(t := f.read(4)) == 4:
                            b = f.read(int.from_bytes(t, "big"))
                            with trava:
                                outro.stdin.write(t + b)
                    except OSError:
                        pass

                def volta():
                    try:
                        while b := outro.stdout.read(65536):
                            c.sendall(b)
                    except OSError:
                        pass

                for f in (ida, volta):
                    threading.Thread(target=f, daemon=True).start()
                m.esperar_texto("[rede] escutando", 240)
                with trava:
                    outro.stdin.write(bytes(4))
                assert m.esperar_fim(200) == CERTO, m.texto()[-1500:] + ouvir()[-1500:]
                t = m.texto()
                c.close()
        r = ouvir()
        tem(t, "nomes certos", "atendeu o Linux", "[rede] certo")
        tem(r, "nomes: resposta cortada", "nomes: perguntado por TCP", "linux: 6 conversas certas")
        tempos = re.findall(r"(IPv\d): \d+ bytes de ida e volta em (\d+) ms", t)
        ecos = re.findall(r"(\d+) received", r)
        assert perda or ecos == ["10", "10"], r
        print(f"    {placa}, perda {perda}%: " + ", ".join(f"{a} {b} ms" for a, b in tempos) + f", ecos {ecos}")
    except Exception as e:
        # O WSL pode ser encerrado por fora no meio da prova: continua falha, mas não é do kernel.
        if (c := outro.poll()) is not None:
            raise AssertionError(f"o Linux do outro lado caiu no meio da prova (código {c}); repita") from e
        raise
    finally:
        outro.kill()
        outro.wait()
        recados.close()


def aguardar(f, limite, falha, detalhe=lambda: ""):
    fim = time.monotonic() + limite
    while not f():
        assert time.monotonic() < fim, f"{falha}: {detalhe()[-1000:]}"
        time.sleep(0.1)


def caso_virtuais(pasta):
    """Uma máquina virtual mínima parte, roda e não alcança nada que não seja dela."""
    dupla = [] if HARDWARE else ["-cpu", "qemu64,+smep,+smap,+svm,+npt"]
    with Maquina(pasta, com_programas("virtuais"), dupla) as m:
        assert m.esperar_fim(150) == CERTO
        t = m.texto()
    if HARDWARE and "não tem o recurso" in t:
        print("    sem o recurso neste processador")
        return
    tem(t, "a máquina escreveu: ola de dentro da maquina", "devolve tudo")
    print("   ", *re.findall(r"\[virtual\] (.*)", t), sep="\n    ")


def caso_drivers(pasta):
    """Um driver no formato do Windows é carregado, usado e descarregado."""
    with Maquina(pasta, com_programas("drivers")) as m:
        assert m.esperar_fim(120) == CERTO
        t = m.texto()
    chave = "\\Registry\\Machine\\System\\CurrentControlSet\\Services\\eco"
    tem(t, f"[driver] eco: chave {chave}", "[driver] eco: ola de \\Device\\Eco, 0 abertura(s), 0x00000022",
        "[driver] eco: adeus de \\Device\\Eco, 2 abertura(s), 0x0000BEEF", "recusado: falta IoCreateDevicX")
    print("   ", *re.findall(r"\[drivers\] (.*)", t), sep="\n    ")


def boot_assinado():
    """Boot com a chave de teste dentro, em pasta própria, e as chaves. Nada disto vai para o repositório."""
    onde = ALVO / "assinado"
    if not (onde / "chaves/boot.bin").exists():
        assinar.criar_chaves(onde / "chaves")
    amb = dict(os.environ, BASCULANTE_CHAVE_BOOT=str(onde / "chaves/boot.bin"))
    subprocess.run(
        ["cargo", "build", "--offline", "-j", "2", "--release", "-p", "basculante-boot",
         "--target", "x86_64-unknown-uefi", "--target-dir", onde],
        cwd=RAIZ, env=amb, check=True,
    )
    return onde / "chaves", (onde / "x86_64-unknown-uefi/release/basculante-boot.efi").read_bytes()


def caso_assinado(pasta):
    """Secure Boot com chave própria: só inicia o que o dono assinou, do boot aos programas."""
    chaves, efi = boot_assinado()
    pasta = Path(pasta)
    base = com_programas("quem")
    base["EFI/BOOT/BOOTX64.EFI"] = assinar.assinar_efi(chaves, efi)
    for c in [c for c in base if c.startswith("bascula/")]:
        base[c.rsplit(".", 1)[0] + ".sig"] = assinar.assinar_arquivo(chaves, "\\" + c, base[c])

    def ligar(troca, *textos, certo=False):
        with Maquina(pasta, {**base, **troca}, seguro=True) as m:
            if certo:
                assert m.esperar_fim(90) == CERTO
            else:
                m.esperar_texto(textos[0], 60)
            t = m.texto()
        tem(t, *textos)
        assert certo or "kernel principal no ar" not in t
        return t

    # A chave entra no firmware a pedido da pessoa.
    with Maquina(pasta, {**base, "bascula/dono.var": assinar.variavel(chaves)}, seguro=True) as m:
        m.esperar_texto("S grava a do disco", 60)
        tem(m.texto(), "Secure Boot: desligado")
        m.tecla("s")
        # Com -no-reboot, o reinício encerra o QEMU.
        m.processo.wait(60)
        tem(m.texto(), "Chave gravada")
    ligar({}, "Secure Boot: ligado. Arquivos assinados: sim", "kernel principal no ar", certo=True)
    # O firmware recusa o boot sem assinatura, ou mudado depois de assinado.
    mudado = bytearray(base["EFI/BOOT/BOOTX64.EFI"])
    onde = mudado.index("Basculante: boot".encode())
    mudado[onde] ^= 1
    for ruim in (efi, bytes(mudado)):
        t = ligar({"EFI/BOOT/BOOTX64.EFI": ruim}, "Access Denied")
        assert "Basculante: boot" not in t, "o boot rodou"
    # E o boot recusa o que não for do dono.
    kernel = base["bascula/kernel.elf"]
    ligar({"bascula/kernel.elf": kernel[:-1] + bytes([kernel[-1] ^ 1])}, "ERRO no boot: assinatura errada")
    ligar({"bascula/kernel.elf": base["bascula/reserva.elf"], "bascula/kernel.sig": base["bascula/reserva.sig"]},
          "ERRO no boot: assinatura errada")
    ligar({"bascula/boot.cfg": config("falha").encode()}, "ERRO no boot: assinatura errada")
    ligar({"bascula/quem.sig": b"x"}, "ERRO no boot: assinatura errada")
    sem = {c: b for c, b in base.items() if c != "bascula/kernel.sig"}
    base.clear()
    base.update(sem)
    ligar({}, "ERRO no boot: arquivo sem assinatura")
    print("    chave própria gravada; um boot certo e sete recusados")


def caso_dispositivos(pasta):
    """PCI igual ao do QEMU; disco lido e gravado; placa de rede aberta; imagem mostrada."""
    pasta = Path(pasta)
    segundo = os.urandom(512)
    marca = b"BASCULANTE DISCO DE TESTE".ljust(512, b"\0")
    (pasta / "dados.img").write_bytes((marca + segundo).ljust(1 << 20, b"\0"))
    extras = [
        "-drive", "if=none,id=dados,format=raw,file=dados.img",
        "-device", "virtio-blk-pci,drive=dados",
        "-netdev", "user,id=rede,restrict=on", "-device", "virtio-net-pci,netdev=rede",
        "-device", "virtio-gpu-pci,id=placa",
        # Uma ponte com um dispositivo atrás, para provar a busca em outros barramentos.
        "-device", "pcie-root-port,id=ponte,chassis=1", "-device", "virtio-rng-pci,bus=ponte",
        # Outra raiz, que começa no barramento 64, e uma placa que tem número de série depois do byte 256.
        "-device", "pxb-pcie,bus_nr=64,id=outra", "-device", "pcie-root-port,bus=outra,id=longe,chassis=2",
        "-device", "virtio-rng-pci,bus=longe",
        "-netdev", "user,id=rede2,restrict=on", "-device", "e1000e,bus=pcie.0,netdev=rede2,mac=52:54:00:ab:cd:ef",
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
    tem(t, "disco: 2048 setores", "leitura e gravação certas", "rede: placa 52:54:00", "número de série 525400ffffabcdef")
    assert int(re.search(r"certas, (\d+) interrup", t)[1]) >= 5, "o disco não interrompeu"
    dados = (pasta / "dados.img").read_bytes()
    assert dados[:512] == marca and dados[512:1024] == segundo == dados[1024:1536]
    assert not any(dados[1536:]), "gravou onde não devia"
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
                for s in [*Path(pasta).rglob("serial.txt"), *Path(pasta).rglob("qemu.txt"), *Path(pasta).rglob("linux.txt")]:
                    print(f"--- {s.name}\n{s.read_bytes().decode('utf-8', 'replace')[-3000:]}\n---")
            print(f"{nome}: {r} ({time.monotonic() - inicio:.1f} s)", flush=True)
    print("TUDO CERTO" if not falhas else f"{falhas} caso(s) com falha")
    return 1 if falhas else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(principal(sys.argv[1:]))
