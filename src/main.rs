use bevy::prelude::*;
use bevy::color::palettes::basic::*;
use bevy::camera_controller::free_camera::{FreeCamera, FreeCameraPlugin};

#[derive(Component, Clone, Copy)]
pub struct Brick;

#[derive(Component, Clone, Copy)]
pub struct Size(UVec3);
impl From<(u32, u32, u32)> for Size {
    fn from(value: (u32, u32, u32)) -> Self {
        Self((value.0, value.1, value.2).into())
    }
}

#[derive(Component, Clone, Copy)]
pub struct Position(IVec3);
impl From<(i32, i32, i32)> for Position {
    fn from(value: (i32, i32, i32)) -> Self {
        Self((value.0, value.1, value.2).into())
    }
}
impl From<(f32, f32, f32)> for Position {
    fn from(value: (f32, f32, f32)) -> Self {
        Self((value.0 as i32, value.1 as i32, value.2 as i32).into())
    }
}
impl From<Vec3> for Position {
    fn from(value: Vec3) -> Self {
        Self((value.x as i32, value.y as i32, value.z as i32).into())
    }
}
impl Position {
    pub fn to_brick_transform(&self) -> Transform {
        Transform::from_xyz(self.0.x as f32, self.0.y as f32 * 0.9, self.0.z as f32)
    }
    pub fn to_transform(&self) -> Transform {
        Transform::from_xyz(self.0.x as f32, self.0.y as f32, self.0.z as f32)
    }
}

#[derive(Resource)]
struct LegoAssets {
    stud_mesh: Handle<Mesh>,
    ghost_brick: Option<Entity>,
}
impl FromWorld for LegoAssets {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        
        let stud_mesh = meshes.add(Cylinder::new(Self::STUD_RADIUS, Self::STUD_HEIGHT));

        Self {
            stud_mesh,
            ghost_brick: None,
        }
    }
}
impl LegoAssets {
    const STUD_RADIUS: f32 = 0.3;
    const STUD_HEIGHT: f32 = 0.18;
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut lego_assets: Res<LegoAssets>
) {
    add_brick_to_scene((2, 1, 4), (0, 0, 0), &mut commands, &mut meshes, &mut materials, &mut lego_assets);
    add_brick_to_scene((2, 1, 4), (1, 1, 0), &mut commands, &mut meshes, &mut materials, &mut lego_assets);

    commands.spawn((
        AmbientLight {
            color: Color::WHITE,
            brightness: 3000.0,
            affects_lightmapped_meshes: true,
        },
    ));
    commands.spawn((
        DirectionalLight {
            color: Color::WHITE,
            illuminance: 4000.0,
            shadow_maps_enabled: true,
            ..Default::default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y)
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(3., 3., 5.).looking_at((0., 0., 0.).into(), Vec3::Y),
        FreeCamera {
            walk_speed: 20.0,
            run_speed: 40.0,
            ..Default::default()
        },
        TransformGizmoCamera
    ));
}

fn add_brick_to_scene(
    size: impl Into<Size>,
    position: impl Into<Position>,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    lego_assets: &mut Res<LegoAssets>
) {
    let size = size.into();
    let position = position.into();

    commands.spawn((
        Brick,
        Mesh3d(meshes.add(Cuboid::from_size(Vec3::new(size.0.x as f32, size.0.y as f32 * 0.9, size.0.z as f32)))),
        MeshMaterial3d(materials.add(Color::from(RED))),
        position.to_brick_transform(),
        position,
        size,
    )).observe(|trigger: On<PointerClick>,
                            mut focused: Query<(Entity, &mut Transform, &mut Position), With<TransformGizmoFocus>>,
                            mut commands: Commands,
                            mut meshes: ResMut<Assets<Mesh>>,
                            mut materials: ResMut<Assets<StandardMaterial>>,
                            mut lego_assets: Res<LegoAssets>| {
        // fixes the bug that the grid snap won't occur if you immediately unselect the brick
        for (_, mut transform, mut position) in &mut focused {
            let snapx = transform.translation.x.round();
            let snapy = transform.translation.y.round();
            let snapz = transform.translation.z.round();
            
            transform.translation = Vec3::new(snapx, snapy * 0.9, snapz);
            position.0 = IVec3::new(snapx as i32, snapy as i32, snapz as i32);
        }
        
        if !matches!(trigger.button, PointerButton::Primary) { return; }
        for (entity, _, _) in focused {
            commands.entity(entity).remove::<TransformGizmoFocus>();
        }
        commands.entity(trigger.entity).insert(TransformGizmoFocus);

        // test to place blocks when clicking the left mouse button
        /*let target_size = (2, 1, 4);

        let (Some(hit_pos), Some(hit_normal)) = (trigger.hit.position, trigger.hit.normal) else { return; };

        let world_position = hit_pos + hit_normal * Vec3::new(2., 1., 4.) * 0.5 - Vec3::new(0.1, 0.1, 0.1);

        let newx = world_position.x.round() as i32;
        let newy = (world_position.y / 0.9).round() as i32;
        let newz = world_position.z.round() as i32;

        add_brick_to_scene(target_size, (newx, newy, newz), &mut commands, &mut meshes, &mut materials, &mut lego_assets)*/
    }).with_children(|commands| {
        for i in 0..size.0.x {
            for j in 0..size.0.z {
                let posi = i as f32 - size.0.x as f32 / 2.0 + 0.5;
                let posj = j as f32 - size.0.z as f32 / 2.0 + 0.5;

                commands.spawn((
                    Mesh3d(lego_assets.stud_mesh.clone()),
                    MeshMaterial3d(materials.add(Color::from(RED))),
                    Transform::from_xyz(
                        posi,
                        size.0.y as f32 / 2. * 0.9 + LegoAssets::STUD_HEIGHT/2.0,
                        posj
                    ),
                ));
            }
        }
    });
}

fn switch_gizmo_modes(key: Res<ButtonInput<KeyCode>>, mut settings: ResMut<TransformGizmoSettings>) {
    if key.just_pressed(KeyCode::Digit1) {
        settings.mode = TransformGizmoMode::Translate;
    } else if key.just_pressed(KeyCode::Digit2) {
        settings.mode = TransformGizmoMode::Rotate;
    } else if key.just_pressed(KeyCode::Digit3) {
        settings.mode = TransformGizmoMode::Scale;
    }
}

fn snap_bricks_to_grid(trigger: Res<ButtonInput<MouseButton>>, mut query: Query<(&mut Transform, &mut Position), (With<Brick>, With<TransformGizmoFocus>)>) {
    if !trigger.just_released(MouseButton::Left) { return; }
    
    for (mut transform, mut position) in query {
        let snapx = transform.translation.x.round();
        let snapy = transform.translation.y.round();
        let snapz = transform.translation.z.round();
        
        transform.translation = Vec3::new(snapx, snapy * 0.9, snapz);
        position.0 = IVec3::new(snapx as i32, snapy as i32, snapz as i32);
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MeshPickingPlugin)
        .add_plugins(FreeCameraPlugin)
        .add_plugins(TransformGizmoPlugin)
        .insert_resource(TransformGizmoSettings {
            mode: TransformGizmoMode::Translate,
            snap_translate: Some(0.1),
            snap_rotate: Some(std::f32::consts::FRAC_PI_2),
            snap_scale: Some(1.0),
            ..Default::default()
        })
        .insert_resource(ClearColor(Color::srgb(0.1, 0.2, 0.3)))
        .init_resource::<LegoAssets>()
        .add_systems(Startup, setup_scene)
        .add_systems(Update, (snap_bricks_to_grid, switch_gizmo_modes).chain())
        .run();
}
