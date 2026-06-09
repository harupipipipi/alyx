pub trait RenderPlanExecutor<Config> {
    fn new(config: Config) -> Self;
    fn run(&self);
}

pub trait EventPlanExecutor<Config> {
    fn new(config: Config) -> Self;
    fn run(&self);
}
