//! Teste manual de `single_instance`: a primeira execução fica ouvindo por 6 s e
//! imprime o que receber; as seguintes entregam seus argumentos e saem.
fn main() {
    let primeira = fluent::single_instance("teste-instancia", |args| println!("recebido: {args:?}"));
    if !primeira {
        println!("entregue para a primeira instância");
        return;
    }
    println!("primeira instância");
    let t = slint::Timer::default();
    t.start(slint::TimerMode::SingleShot, std::time::Duration::from_secs(6), || {
        let _ = slint::quit_event_loop();
    });
    slint::run_event_loop_until_quit().unwrap();
}
