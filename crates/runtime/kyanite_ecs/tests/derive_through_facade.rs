//! A game-like module that only imports the facade prelude must be able to derive components.

mod game {
    use kyanite_ecs::prelude::*;

    #[derive(Component, Debug, PartialEq)]
    pub struct Coins(pub u32);

    #[derive(Resource, Default)]
    pub struct Score(pub u32);

    #[derive(Message)]
    pub struct CoinPicked;

    pub fn announce(mut writer: MessageWriter<CoinPicked>) {
        writer.write(CoinPicked);
    }

    pub fn count(query: Query<&Coins>, mut score: ResMut<Score>) {
        score.0 = query.iter().map(|coins| coins.0).sum();
    }
}

#[test]
fn derives_work_with_the_prelude_only() {
    use kyanite_ecs::prelude::World;
    let mut world = World::new();
    world.init_resource::<game::Score>();
    world.spawn(game::Coins(2));
    world.spawn(game::Coins(3));
    let mut schedule = kyanite_ecs::engine::Schedule::default();
    schedule.add_systems(game::count);
    let _ = game::announce;
    schedule.run(&mut world);
    assert_eq!(world.resource::<game::Score>().0, 5);
}
