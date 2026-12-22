//! `EndGatewayBlock.entityInside` for the entity kinds beyond the items and
//! mobs: a gateway sends arrows, other projectiles, XP orbs, primed TNT and
//! falling blocks to its exit with their motion kept.

use super::super::native_machines::tests::server_game;
use super::super::{Dim, FallingBlock, Game};
use horizon_client::chunk::Chunk;
use horizon_client::containers::{BlockEntity, EndGateway};
use horizon_client::mobs::Mob;
use horizon_client::projectiles::{Projectile, ProjectileKind};
use horizon_core::geometry::Vec3;
use horizon_core::position::BlockPos;
use std::sync::Arc;

const GATEWAY: [i32; 3] = [40, 64, 8];
const EXIT: [i32; 3] = [80, 64, 8];

/// The End with a fresh gateway at [`GATEWAY`] whose exit is [`EXIT`].
fn world(resources: &mut Option<Arc<crate::game::Resources>>) -> Game<'_> {
    let mut game = server_game(resources);
    game.dim = Dim::End;
    // This fixture relocates the level in place rather than loading another one.
    // Rebind its owners to the new dimension as well.
    game.reset_entity_residency();
    game.settings.simulation_distance = 4;
    game.settings.render_distance = 12;
    game.player = Some(
        horizon_client::motion::PlayerMotion::new(game.motion, Vec3::new(8.5, 65.0, 8.5)).unwrap(),
    );
    for c in [(2, 0), (5, 0)] {
        game.world
            .chunks
            .insert(c, Arc::new(Chunk::empty(c.0, c.1)));
    }
    let state = game
        .pack
        .assets
        .registry
        .default_state("minecraft:end_gateway")
        .unwrap();
    game.world
        .set(GATEWAY[0], GATEWAY[1], GATEWAY[2], state)
        .unwrap();
    game.world.block_entities.insert(
        (GATEWAY[0], GATEWAY[1], GATEWAY[2]),
        BlockEntity::EndGateway(EndGateway {
            age: 300,
            exit_portal: Some(EXIT),
            exact_teleport: true,
        }),
    );
    game
}

/// Gateway discovery (an arrow or a falling block goes through in that pass),
/// next-tick handling and arrival, without ticking entity motion.
fn through(game: &mut Game<'_>) {
    game.find_end_gateway_portals();
    game.handle_end_gateway_portals();
    game.resolve_end_gateway_arrivals().unwrap();
}

fn exit() -> Vec3 {
    Vec3::new(
        f64::from(EXIT[0]) + 0.5,
        f64::from(EXIT[1]),
        f64::from(EXIT[2]) + 0.5,
    )
}

fn assert_moved(position: Vec3, velocity: Vec3, motion: Vec3) {
    assert_eq!(position, exit());
    assert_eq!(velocity, motion);
}

#[test]
#[ignore = "daily"]
fn an_arrow_through_an_end_gateway_keeps_its_motion() {
    let mut resources = None;
    let mut game = world(&mut resources);
    let at = Vec3::new(40.5, 64.3, 8.5);
    let mut arrow = Projectile::new(
        ProjectileKind::Arrow {
            base_damage: 2.0,
            critical: false,
            effect: None,
        },
        at,
        None,
    );
    arrow.velocity = Vec3::new(1.5, 0.1, 0.0);
    game.add_projectile(arrow);
    let id = game.creatures.projectiles.last().unwrap().id;
    through(&mut game);
    let arrow = game
        .creatures
        .projectiles
        .iter()
        .find(|p| p.id == id)
        .expect("the arrow is still in the level");
    assert_moved(arrow.position, arrow.velocity, Vec3::new(1.5, 0.1, 0.0));
}

#[test]
#[ignore = "daily"]
fn an_experience_orb_through_an_end_gateway_keeps_its_motion() {
    let mut resources = None;
    let mut game = world(&mut resources);
    game.add_orb([40.5, 64.2, 8.5], 1);
    let orb = game.orbs.last_mut().unwrap();
    orb.velocity = Vec3::new(0.1, 0.2, 0.0);
    let (id, motion) = (orb.id, orb.velocity);
    through(&mut game);
    let orb = game
        .orbs
        .iter()
        .find(|o| o.id == id)
        .expect("the orb is still in the level");
    assert_moved(orb.position, orb.velocity, motion);
}

#[test]
#[ignore = "daily"]
fn primed_tnt_through_an_end_gateway_keeps_its_motion() {
    let mut resources = None;
    let mut game = world(&mut resources);
    game.add_primed_tnt(
        BlockPos::new(GATEWAY[0], GATEWAY[1], GATEWAY[2]),
        0.0,
        80,
        None,
        None,
    );
    let id = game.next_entity;
    game.tnts.iter_mut().find(|t| t.id == id).unwrap().velocity = Vec3::new(0.2, 0.1, 0.0);
    through(&mut game);
    let tnt = game
        .tnts
        .iter()
        .find(|t| t.id == id)
        .expect("the TNT is still in the level");
    assert_moved(tnt.position, tnt.velocity, Vec3::new(0.2, 0.1, 0.0));
}

/// Sand in the gateway, moving; its id.
fn add_sand(game: &mut Game<'_>) -> u32 {
    let state = game
        .pack
        .assets
        .registry
        .default_state("minecraft:sand")
        .unwrap();
    let at = Vec3::new(40.5, 64.2, 8.5);
    let damage = horizon_client::falling_block::Damage::falling(&game.res.facts().get(state).name);
    game.next_entity += 1;
    let id = game.next_entity;
    game.falling.push(FallingBlock {
        attachment_lifetime: Default::default(),
        rotation: [0.0, 0.0],
        join: Default::default(),
        id,
        state,
        start_pos: BlockPos::new(GATEWAY[0], GATEWAY[1], GATEWAY[2]),
        position: at,
        previous: at,
        velocity: Vec3::new(0.05, -0.04, 0.0),
        age: 0,
        no_gravity: true,
        portal: Default::default(),
        drop_item: true,
        fall_distance: 0.0,
        on_ground: false,
        stuck: Vec3::ZERO,
        damage,
        saved: None,
        support: Default::default(),
        size_answer: None,
    });
    id
}

#[test]
#[ignore = "daily"]
fn a_falling_block_through_an_end_gateway_keeps_its_motion() {
    let mut resources = None;
    let mut game = world(&mut resources);
    let id = add_sand(&mut game);
    through(&mut game);
    let falling = game
        .falling
        .iter()
        .find(|f| f.id == id)
        .expect("the falling block is still in the level");
    assert_moved(
        falling.position,
        falling.velocity,
        Vec3::new(0.05, -0.04, 0.0),
    );
}

/// The control: a mob already travelled before the fix; it keeps its motion.
#[test]
#[ignore = "daily"]
fn a_moving_mob_through_an_end_gateway_keeps_its_motion() {
    let mut resources = None;
    let mut game = world(&mut resources);
    let kind = game
        .res
        .mob_types()
        .get("minecraft:zombie")
        .unwrap()
        .clone();
    game.next_entity += 1;
    let id = game.next_entity;
    let at = Vec3::new(40.5, 64.0, 8.5);
    let mut mob = Mob::new(id, kind, at, 0.0);
    mob.velocity = Vec3::new(0.1, 0.0, 0.0);
    game.mobs.push(mob);
    through(&mut game);
    let mob = game
        .mobs
        .iter()
        .find(|m| m.id == id)
        .expect("the mob is still in the level");
    assert_moved(mob.position, mob.velocity, Vec3::new(0.1, 0.0, 0.0));
}

/// A primed TNT whose exit has not loaded yet keeps its fuse: it must not
/// burn it, and explode, at the source gateway while it waits.
#[test]
#[ignore = "daily"]
fn primed_tnt_holds_its_fuse_while_its_exit_loads() {
    let mut resources = None;
    let mut game = world(&mut resources);
    // The exit's chunk is not there yet.
    let exit_chunk = (EXIT[0] >> 4, EXIT[2] >> 4);
    game.world.chunks.remove(&exit_chunk);
    game.add_primed_tnt(
        BlockPos::new(GATEWAY[0], GATEWAY[1], GATEWAY[2]),
        0.0,
        1,
        None,
        None,
    );
    let id = game.next_entity;
    through(&mut game);
    assert!(game.waiting_at_gateway(id), "the TNT waits for its exit");
    let i = game
        .tnts
        .iter()
        .position(|t| t.id == id)
        .expect("the TNT is still in the level");
    game.tick_one_tnt(i, &[]).unwrap();
    let tnt = game
        .tnts
        .iter()
        .find(|t| t.id == id)
        .expect("it did not explode at the source");
    assert_eq!(tnt.fuse, 1, "its fuse is held while it waits");
    // The exit loads: the TNT arrives where the gateway leads, still alive.
    game.world
        .chunks
        .insert(exit_chunk, Arc::new(Chunk::empty(exit_chunk.0, exit_chunk.1)));
    game.resolve_end_gateway_arrivals().unwrap();
    let tnt = game
        .tnts
        .iter()
        .find(|t| t.id == id)
        .expect("it arrived alive");
    assert_eq!(tnt.position, exit());
}

/// A falling block whose exit has not loaded yet waits: it must not fall on,
/// and land, at the source gateway.
#[test]
#[ignore = "daily"]
fn a_falling_block_does_not_fall_on_while_its_exit_loads() {
    let mut resources = None;
    let mut game = world(&mut resources);
    game.world.chunks.remove(&(EXIT[0] >> 4, EXIT[2] >> 4));
    let id = add_sand(&mut game);
    through(&mut game);
    assert!(game.waiting_at_gateway(id));
    let i = game.falling.iter().position(|f| f.id == id).unwrap();
    let before = game.falling[i].position;
    game.tick_one_falling(i, &[]).unwrap();
    let sand = game.falling.iter().find(|f| f.id == id).unwrap();
    assert_eq!((sand.position, sand.age), (before, 0));
}

/// `FireworkRocketEntity.tick`: `Entity.baseTick` handles the portal before the
/// life count, so a rocket on its last tick bursts at the exit.
#[test]
#[ignore = "daily"]
fn a_rocket_on_its_last_tick_goes_through_before_it_bursts() {
    for exit_loaded in [true, false] {
        let mut resources = None;
        let mut game = world(&mut resources);
        if !exit_loaded {
            game.world.chunks.remove(&(EXIT[0] >> 4, EXIT[2] >> 4));
        }
        let at = Vec3::new(40.5, 64.3, 8.5);
        let mut rocket = crate::game::fireworks::Rocket::remote(71, at, Vec3::ZERO);
        rocket.attached = false;
        rocket.attached_to = None;
        (rocket.life, rocket.lifetime) = (10, 10);
        game.next_entity = 71;
        game.rockets.push(rocket);
        // It enters with the move of one tick and goes through in the next.
        game.find_end_gateway_portals();
        assert_eq!(game.rockets[0].position, at);
        game.handle_rocket_gateway_portals();
        if exit_loaded {
            assert_eq!(game.rockets[0].position, exit());
            game.tick_rockets();
            assert!(game.rockets.is_empty(), "it burst, at the exit");
        } else {
            game.tick_rockets();
            assert_eq!(game.rockets.len(), 1, "it waits for the exit to load");
            assert_eq!(game.rockets[0].life, 10);
        }
    }
}

/// `Entity.canUsePortal(false)` turns passengers away: a stand that joined
/// before the boat it rides leaves the gateway to the boat.
#[test]
#[ignore = "daily"]
fn a_passenger_leaves_the_gateway_to_its_vehicle() {
    for rides in [true, false] {
        let mut resources = None;
        let mut game = world(&mut resources);
        let at = Vec3::new(40.5, 64.0, 8.5);
        let (stand, boat) = (81, 82);
        game.next_entity = 82;
        game.armor_stands
            .push(horizon_client::entities::ArmorStand::new(stand, at, 0.0));
        game.boats
            .push(crate::game::boats::Boat::new(boat, "oak".into(), at, 0.0));
        if rides {
            game.link_loaded_passenger(stand, boat);
        }
        game.find_end_gateway_portals();
        let taken = |id| {
            game.end
                .gateways
                .get(&id)
                .is_some_and(|t| t.clone().travel_with_delay(true, 0).is_some())
        };
        // Alone, the stand is first in the gateway and takes it.
        assert_eq!((taken(stand), taken(boat)), (!rides, rides));
    }
}

/// `LlamaSpit.tick` never applies block effects: spit flies on.
#[test]
#[ignore = "daily"]
fn llama_spit_flies_through_a_gateway_untouched() {
    let mut resources = None;
    let mut game = world(&mut resources);
    let at = Vec3::new(40.5, 64.3, 8.5);
    game.add_projectile(Projectile::new(ProjectileKind::LlamaSpit, at, None));
    through(&mut game);
    assert_eq!(game.creatures.projectiles[0].position, at);
    assert!(game.end.gateways.is_empty());
}
