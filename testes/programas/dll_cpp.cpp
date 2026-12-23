// DLL em C++ com a própria biblioteca C embutida: objetos globais, exceções e variáveis por thread.
#include <cstdio>
#include <stdexcept>
#include <string>
static void diz(const char *t) { std::printf("    %s\n", t); std::fflush(stdout); }
struct Global { std::string nome = "um texto que passa do espaco interno"; Global() { diz("global nasce"); } ~Global() { diz("global morre"); } } global;
struct Local { const char *n; ~Local() { diz(n); } };
struct PorThread { int v = 5; ~PorThread() { diz("por thread morre"); } };
extern "C" {
__declspec(dllexport) void lancar(int v) { Local l{"local da dll"}; if (v < 0) throw v; throw std::runtime_error("erro " + std::to_string(v) + " de " + global.nome); }
__declspec(dllexport) int atraves(void (*f)()) { Local l{"passou pela dll"}; f(); return 1; }
__declspec(dllexport) int segura(void (*f)()) { try { f(); } catch (const std::exception &e) { diz(e.what()); return 2; } return 0; }
__declspec(dllexport) int soma_thread() { thread_local PorThread p; return ++p.v; }
}
