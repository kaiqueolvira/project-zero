// Exceções de C++ entre o programa e uma DLL, e DLL ligada só no primeiro uso (delay load).
#include <cstdio>
#include <stdexcept>
#include <thread>
extern "C" {
__declspec(dllimport) void *GetModuleHandleW(const wchar_t *nome);
__declspec(dllimport) void lancar(int v);
__declspec(dllimport) int atraves(void (*f)());
__declspec(dllimport) int segura(void (*f)());
__declspec(dllimport) int soma_thread();
__declspec(dllimport) int quatro(void);
__declspec(dllimport) int ninguem(void);
}
struct Meu { int v; };
static int tentar() { __try { return ninguem(); } __except (std::printf("  tardia %x\n", (unsigned)_exception_code()), 1) { return -1; } }
int main() {
    std::setvbuf(stdout, nullptr, _IONBF, 0);
    try { lancar(3); } catch (const std::runtime_error &e) { std::printf("  %s\n", e.what()); }
    try { lancar(-4); } catch (int v) { std::printf("  numero %d\n", v); }
    try { atraves([] { throw Meu{9}; }); } catch (const Meu &m) { std::printf("  meu %d\n", m.v); }
    std::printf("  segura %d\n", segura([] { throw std::logic_error("do programa"); }));
    std::printf("  thread %d %d\n", soma_thread(), soma_thread()); std::thread([] { std::printf("  outra %d\n", soma_thread()); }).join(); std::printf("  thread %d\n", soma_thread());
    std::printf("  antes %d\n", GetModuleHandleW(L"quatro.dll") != nullptr); std::printf("  quatro %d\n", quatro()); std::printf("  depois %d\n", GetModuleHandleW(L"quatro.dll") != nullptr);
    std::printf("  tentar %d\n", tentar());
    return 8;
}
