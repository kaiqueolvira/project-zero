#include <atomic>
#include <chrono>
#include <condition_variable>
#include <cstdio>
#include <future>
#include <mutex>
#include <shared_mutex>
#include <stdexcept>
#include <string>
#include <thread>
#include <vector>
using namespace std::chrono_literals;
struct Marca { std::string nome; ~Marca() { printf("  fim de %s\n", nome.c_str()); } };
thread_local Marca marca{"ninguem"};
std::once_flag unica;
int main() {
    std::mutex m; std::condition_variable cv; std::vector<int> itens; long soma = 0; std::atomic<int> atomico{0};
    {
        std::vector<std::thread> t;
        for (int i = 0; i < 4; i++) t.emplace_back([&, i] { for (int k = 0; k < 5000; k++) { std::lock_guard<std::mutex> g(m); soma += i; atomico++; } std::call_once(unica, [] { puts("  uma vez"); }); });
        for (auto &x : t) x.join();
        printf("soma %ld %d\n", soma, atomico.load());
    }
    std::thread consumidor([&] { int s = 0; for (int n = 0; n < 100; n++) { std::unique_lock<std::mutex> g(m); cv.wait(g, [&] { return !itens.empty(); }); s += itens.back(); itens.pop_back(); } printf("consumiu %d\n", s); });
    for (int i = 0; i < 100; i++) { { std::lock_guard<std::mutex> g(m); itens.push_back(i); } cv.notify_one(); }
    consumidor.join();
    { std::unique_lock<std::mutex> g(m); printf("prazo %d\n", cv.wait_for(g, 20ms) == std::cv_status::timeout); }
    std::thread([] { marca.nome = "thread"; puts("na thread"); }).join();
    std::promise<int> p; auto f = p.get_future();
    std::thread quebra([&] { try { throw std::runtime_error("na outra"); } catch (...) { p.set_exception(std::current_exception()); } });
    quebra.join();
    try { f.get(); } catch (std::exception &e) { printf("recebi %s\n", e.what()); }
    std::packaged_task<int(int)> tarefa([](int x) { return x * x; }); auto r = tarefa.get_future();
    std::thread(std::move(tarefa), 12).join(); printf("tarefa %d\n", r.get());
    std::shared_mutex sm; int valor = 0; std::vector<std::thread> v;
    for (int i = 0; i < 3; i++) v.emplace_back([&] { for (int k = 0; k < 2000; k++) { if (k % 5) { std::shared_lock<std::shared_mutex> g(sm); (void)valor; } else { std::unique_lock<std::shared_mutex> g(sm); valor++; } } });
    for (auto &x : v) x.join();
    std::recursive_mutex rm; rm.lock(); rm.lock(); bool outra = true; std::thread([&] { outra = rm.try_lock(); }).join(); rm.unlock(); rm.unlock();
    std::timed_mutex tm; tm.lock(); bool prazo = true; std::thread([&] { prazo = tm.try_lock_for(20ms); }).join(); tm.unlock();
    printf("partilhado %d recursivo %d prazo %d\n", valor, outra, prazo);
    std::thread vazia; try { vazia.join(); } catch (std::system_error &e) { printf("erro %d\n", e.code().value()); }
    auto a = std::chrono::steady_clock::now(); std::this_thread::sleep_for(30ms);
    printf("dormiu %d\n", std::chrono::steady_clock::now() - a >= 25ms);
    marca.nome = "principal";
}
