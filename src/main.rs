use bevy::{
    app::{HierarchyPropagatePlugin, Inherited, Propagate, PropagateOver},
    prelude::*,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Component, Deref)]
#[component(immutable)]
struct Tester(bool);

fn main() {
    let mut app = App::new();

    app.add_plugins(HierarchyPropagatePlugin::<Tester>::new(Update));

    app.finish();

    let world = app.world_mut();

    let parent = world.spawn(Propagate(Tester(true))).id();
    let visible_children =
        std::iter::successors(Some(parent), |prev| Some(world.spawn(ChildOf(*prev)).id()))
            .take(4)
            .collect::<Vec<_>>();
    let midway_descendant = world
        .spawn((Propagate(Tester(false)), ChildOf(visible_children[3])))
        .id();
    let hidden_children = std::iter::successors(Some(midway_descendant), |prev| {
        Some(world.spawn(ChildOf(*prev)).id())
    })
    .take(4)
    .collect::<Vec<_>>();

    app.update();

    let world = app.world_mut();
    assert_eq!(world.get::<Tester>(parent).unwrap(), &Tester(true));
    for child in &visible_children {
        assert_eq!(world.get::<Tester>(*child).unwrap(), &Tester(true));
    }
    assert_eq!(
        world.get::<Tester>(midway_descendant).unwrap(),
        &Tester(false)
    );
    for child in &hidden_children {
        assert_eq!(world.get::<Tester>(*child).unwrap(), &Tester(false));
    }

    world.entity_mut(parent).insert(Propagate(Tester(false)));
    world
        .entity_mut(midway_descendant)
        .insert(Propagate(Tester(true)));

    for _ in 0..10 {
        app.update();
    }

    let world = app.world_mut();
    assert_eq!(world.get::<Tester>(parent).unwrap(), &Tester(false));
    for child in &visible_children {
        assert_eq!(world.get::<Tester>(*child).unwrap(), &Tester(false));
    }
    assert_eq!(
        world.get::<Tester>(midway_descendant).unwrap(),
        &Tester(true)
    );
    for child in &hidden_children {
        assert_eq!(world.get::<Tester>(*child).unwrap(), &Tester(true));
    }

    world
        .entity_mut(midway_descendant)
        .remove::<Propagate<Tester>>()
        .insert((
            PropagateOver::<Tester>::default(),
            Tester(true),
            ChildOf(visible_children[3]),
        ));

    let mut mut_midway_descendant = world.entity_mut(midway_descendant);
    let mut midway_tester = mut_midway_descendant
        .get_mut::<Inherited<Tester>>()
        .unwrap();
    midway_tester.set_added();
    midway_tester.set_changed();

    for _ in 0..10 {
        app.update();
    }

    let world = app.world_mut();
    assert_eq!(world.get::<Tester>(parent).unwrap(), &Tester(false));
    for child in &visible_children {
        assert_eq!(world.get::<Tester>(*child).unwrap(), &Tester(false));
    }
    assert_eq!(
        world.get::<Tester>(midway_descendant).unwrap(),
        &Tester(true)
    );
    for child in &hidden_children {
        println!("a");
        assert_eq!(world.get::<Tester>(*child).unwrap(), &Tester(false));
    }
}
