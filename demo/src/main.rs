use demo::configure_app;
use rende_rs::app::App;

fn main() -> anyhow::Result<()> {
  App::initialise_logging();
  let mut app = App::new();

  configure_app(&mut app);

  app.run()
}
