use bevy::{
    color::palettes::basic,
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};

#[derive(Resource)]
struct CellAssets {
    x: Handle<Image>,
    o: Handle<Image>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Player {
    X,
    O,
}

impl Player {
    fn next(self) -> Self {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }
}

#[derive(Component)]
struct Cell(usize);

#[derive(Component)]
struct PlayerOccupancy(Player);

#[derive(Component)]
struct Board {
    current_player: Player,
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(Camera2d);

    let body = commands
        .spawn(Node {
            width: percent(100),
            height: percent(100),
            display: Display::Flex,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .id();

    let board = commands
        .spawn((
            Board {
                current_player: Player::X,
            },
            Node {
                display: Display::Grid,
                grid_template_rows: vec![GridTrack::auto(), GridTrack::auto(), GridTrack::auto()],
                grid_template_columns: vec![
                    GridTrack::auto(),
                    GridTrack::auto(),
                    GridTrack::auto(),
                ],
                row_gap: px(10),
                column_gap: px(10),
                ..default()
            },
            Outline::new(px(10), px(10), basic::WHITE.into()),
        ))
        .id();

    commands.entity(body).add_child(board);

    let cell_assets = CellAssets {
        x: assets.load_with_settings("x.png", |settings: &mut ImageLoaderSettings| {
            settings.sampler = ImageSampler::nearest()
        }),
        o: assets.load_with_settings("o.png", |settings: &mut ImageLoaderSettings| {
            settings.sampler = ImageSampler::nearest()
        }),
    };

    commands.insert_resource(cell_assets);

    for i in 0..9 {
        let b = commands
            .spawn((
                Node {
                    width: px(100),
                    height: px(100),
                    ..default()
                },
                Name::new(i.to_string()),
                Button,
                BackgroundColor(basic::WHITE.into()),
                Cell(i),
                ImageNode::default(),
            ))
            .id();
        commands.entity(board).add_child(b);
    }
}

fn click_board(
    mut commands: Commands,
    mut cell_query: Query<
        (Entity, &Interaction, &ChildOf),
        (Changed<Interaction>, With<Button>, Without<PlayerOccupancy>),
    >,
    mut board_query: Query<&mut Board>,
) {
    for (entity, interaction, relations) in &mut cell_query {
        if let Interaction::Pressed = interaction
            && let Ok(mut board) = board_query.get_mut(relations.parent())
        {
            commands
                .entity(entity)
                .insert(PlayerOccupancy(board.current_player));

            board.current_player = board.current_player.next();
        }
    }
}

fn check_win(cell_query: Query<(&ChildOf, &PlayerOccupancy, &Cell)>, board_query: Query<Entity>) {
    let win_lines = [
        [0, 1, 2],
        [0, 3, 6],
        [0, 4, 8],
        [1, 4, 7],
        [2, 4, 6],
        [2, 5, 8],
        [3, 4, 5],
        [6, 7, 8],
    ];

    for board_entity in board_query {
        let mut board_cells = [None; 9];

        for (relations, occupant, cell) in cell_query {
            if relations.parent() == board_entity {
                board_cells[cell.0] = Some(occupant.0);
            }
        }

        for [a, b, c] in win_lines {
            if let (Some(Player::X), Some(Player::X), Some(Player::X)) =
                (board_cells[a], board_cells[b], board_cells[c])
            {
                println!("X wins");
                std::process::exit(0);
            }

            if let (Some(Player::O), Some(Player::O), Some(Player::O)) =
                (board_cells[a], board_cells[b], board_cells[c])
            {
                println!("O wins");
                std::process::exit(0);
            }
        }
    }
}

fn paint_cell_players(gfx: Res<CellAssets>, query: Query<(&mut ImageNode, &PlayerOccupancy)>) {
    for (mut image_node, occupied_by) in query {
        image_node.image = match occupied_by.0 {
            Player::X => gfx.x.clone(),
            Player::O => gfx.o.clone(),
        }
    }
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (click_board, check_win, paint_cell_players))
        .run();

    Ok(())
}
