#include <cstdio>
#include <cstdlib>
#include <exception>
#include <functional>
#include <map>
#include <memory>
#include <new>
#include <stdexcept>
#include <string>
#include <typeinfo>
#include <vector>
struct Ruido {
    std::string nome;
    explicit Ruido(std::string n) : nome(std::move(n)) { printf("  + %s\n", nome.c_str()); }
    Ruido(const Ruido &o) : nome(o.nome + "'") { printf("  c %s\n", nome.c_str()); }
    ~Ruido() { printf("  - %s\n", nome.c_str()); }
};
struct Base { virtual ~Base() {} virtual const char *quem() const { return "base"; } };
struct Outra { int peso = 7; virtual ~Outra() {} };
struct Filha : Base, Outra { const char *quem() const override { return "filha"; } };
struct Meio { Ruido a{"membro"}; Meio() { throw 1; } ~Meio() { puts("  errado"); } };
struct ComBloco { Ruido a; ComBloco() try : a("no bloco") { throw 2.5; } catch (double d) { printf("  construtor %g\n", d); } };

__declspec(noinline) void afundar(int n, int tipo) {
    Ruido r("nivel " + std::to_string(n));
    if (n) return afundar(n - 1, tipo);
    switch (tipo) {
    case 0: throw 42;
    case 1: throw std::runtime_error("texto do erro");
    case 2: throw Filha();
    case 3: throw "literal";
    case 4: { static int x = 9; throw &x; }
    case 5: throw Ruido("lancado");
    case 6: throw nullptr;
    case 7: { std::vector<int> v(3); v.at(10); }
    case 8: { std::string s("abc"); s.substr(9); }
    case 9: { Base b; Base &r2 = b; (void)dynamic_cast<Filha &>(r2); }
    case 10: throw static_cast<unsigned char>(200);
    }
}
void apanhar(int tipo) {
    printf("tipo %d\n", tipo);
    try { afundar(2, tipo); puts("  nao lancou"); }
    catch (int i) { printf("  int %d\n", i); }
    catch (const Outra &o) { printf("  outra %d %s\n", o.peso, typeid(o).name()); }
    catch (const char *t) { printf("  texto %s\n", t ? t : "nulo"); }
    catch (const int *p) { printf("  ponteiro %d\n", *p); }
    catch (Ruido r) { printf("  ruido %s\n", r.nome.c_str()); }
    catch (const std::out_of_range &) { puts("  fora do limite"); }
    catch (const std::exception &e) { printf("  %s: %s\n", typeid(e).name(), e.what()); }
    catch (...) { puts("  qualquer"); }
}
void relancar() {
    puts("relancar");
    try {
        Ruido a("fora");
        try { Ruido b("dentro"); throw std::logic_error("um"); }
        catch (std::exception &e) { Ruido c("no catch"); printf("  peguei %s\n", e.what()); throw; }
    } catch (std::logic_error &e) { printf("  de novo %s\n", e.what()); }
    try { try { throw 1; } catch (int) { Ruido c("troca"); throw std::string("outro"); } }
    catch (std::string &s) { printf("  %s\n", s.c_str()); }
    try { try { throw 5; } catch (int &i) { i = 6; throw; } } catch (int i) { printf("  mudou %d\n", i); }
}
void aninhar() {
    puts("aninhar");
    try { throw 1; }
    catch (int a) {
        try { Ruido r("interno"); throw 2; } catch (int b) { printf("  %d dentro de %d\n", b, a); }
        try { afundar(1, 0); } catch (...) { puts("  terceiro"); }
        printf("  ainda %d\n", a);
    }
    for (int i = 0; i < 5; i++) {
        try { if (i % 2) throw i; if (i == 4) break; printf("  volta %d\n", i); }
        catch (int v) { printf("  laco %d\n", v); continue; }
    }
    auto f = [](int x) -> int { try { throw x; } catch (int y) { return y * 2; } };
    printf("  retorno %d\n", f(21));
    try { try { throw std::runtime_error("causa"); } catch (...) { std::throw_with_nested(std::logic_error("efeito")); } }
    catch (const std::exception &e) {
        printf("  %s por ", e.what());
        try { std::rethrow_if_nested(e); } catch (const std::exception &c) { puts(c.what()); }
    }
}
struct NoFim {
    int antes = std::uncaught_exceptions();
    ~NoFim() { printf("  pendentes %d\n", std::uncaught_exceptions() - antes); try { throw 3; } catch (int i) { printf("  destrutor resolveu %d\n", i); } }
};
int comparar(const void *a, const void *b) { if (*(const int *)a == 3 || *(const int *)b == 3) throw 33; return *(const int *)a - *(const int *)b; }
void variados() {
    puts("variados");
    try { Meio m; } catch (int i) { printf("  construtor lancou %d\n", i); }
    try { ComBloco c; } catch (double d) { printf("  fora %g\n", d); }
    try { NoFim n; throw 4; } catch (int i) { printf("  peguei %d\n", i); }
    std::exception_ptr p;
    try { throw std::runtime_error("guardado"); } catch (...) { p = std::current_exception(); }
    for (int i = 0; i < 2; i++) try { std::rethrow_exception(p); } catch (std::exception &e) { printf("  %s\n", e.what()); }
    try { Ruido lista[3] = {Ruido("x"), Ruido("y"), (throw 8, Ruido("z"))}; } catch (int i) { printf("  lista %d\n", i); }
    try { (void)operator new(size_t(1) << 62); } catch (std::bad_alloc &) { puts("  sem memoria"); }
    try { std::function<void()> vazia; vazia(); } catch (std::bad_function_call &) { puts("  funcao vazia"); }
    int v[] = {5, 1, 3, 2};
    try { qsort(v, 4, sizeof *v, comparar); } catch (int i) { printf("  atravessou a biblioteca %d\n", i); }
    auto u = std::make_unique<Ruido>("dono");
    try { auto outro = std::move(u); throw 0; } catch (int) { printf("  dono vazio %d\n", !u); }
    long soma = 0;
    for (int i = 0; i < 20000; i++) try { std::vector<int> t(8, i); throw t; } catch (std::vector<int> &t) { soma += t[7]; }
    printf("  soma %ld\n", soma);
}
int main(int, char **) {
    for (int i = 0; i < 11; i++) apanhar(i);
    relancar(); aninhar(); variados();
    std::set_terminate([] { puts("terminate"); fflush(stdout); exit(9); });
    [&]() noexcept { Ruido r("sem saida"); throw 1; }();
}
