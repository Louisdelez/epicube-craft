// Genere depuis les gabarits de Minecraft 26.3 (ancient_city) : leurs tailles, leurs connecteurs, la place de leurs
// coffres et de leurs feux, et leurs reservoirs ; rien de leurs blocs. Ne pas modifier a la main.

use super::{c, Tpl};
use crate::kumitate::{Pool, EMPTY, NO_POOL};

/// Les gabarits, dans l'ordre ou les reservoirs les nomment.
pub const TEMPLATES: [Tpl; 56] = [
    Tpl { kind: 0, n: 1, proc: 0, size: [18, 31, 41], conns: &[c([0, 1, 0], 2, 4, 0, 1, 1, 3, false), c([0, 1, 40], 1, 4, 0, 2, 1, 2, false), c([17, 1, 0], 0, 4, 0, 3, 1, 3, false), c([17, 1, 40], 3, 4, 0, 4, 1, 2, false), c([13, 24, 20], 5, 2, 5, 0, NO_POOL, 7, false)], boxes: &[], fires: &[] }, // city_center/city_center_1
    Tpl { kind: 0, n: 2, proc: 0, size: [18, 31, 41], conns: &[c([0, 1, 0], 2, 4, 0, 1, 1, 3, false), c([0, 1, 40], 1, 4, 0, 2, 1, 2, false), c([17, 1, 0], 0, 4, 0, 3, 1, 3, false), c([17, 1, 40], 3, 4, 0, 4, 1, 2, false), c([13, 24, 20], 5, 2, 5, 0, NO_POOL, 7, false)], boxes: &[([9, 8, 20], 0)], fires: &[] }, // city_center/city_center_2
    Tpl { kind: 0, n: 3, proc: 0, size: [18, 31, 41], conns: &[c([0, 1, 0], 2, 4, 0, 1, 1, 3, false), c([0, 1, 40], 1, 4, 0, 2, 1, 2, false), c([17, 1, 0], 0, 4, 0, 3, 1, 3, false), c([17, 1, 40], 3, 4, 0, 4, 1, 2, false), c([13, 24, 20], 5, 2, 5, 0, NO_POOL, 7, false)], boxes: &[], fires: &[] }, // city_center/city_center_3
    Tpl { kind: 1, n: 1, proc: 1, size: [14, 24, 41], conns: &[c([0, 0, 20], 2, 4, 0, 6, 2, 3, false), c([7, 0, 0], 0, 4, 0, 7, 1, 3, false), c([7, 0, 40], 1, 4, 0, 8, 1, 3, false), c([13, 0, 0], 3, 4, 1, 0, NO_POOL, 3, false)], boxes: &[], fires: &[] }, // city_center/walls/bottom_1
    Tpl { kind: 1, n: 2, proc: 1, size: [14, 24, 41], conns: &[c([0, 0, 20], 2, 4, 0, 6, 2, 3, false), c([7, 0, 0], 0, 4, 0, 7, 1, 3, false), c([7, 0, 40], 1, 4, 0, 8, 1, 3, false), c([13, 0, 0], 3, 4, 1, 0, NO_POOL, 3, false)], boxes: &[], fires: &[] }, // city_center/walls/bottom_2
    Tpl { kind: 3, n: 1, proc: 1, size: [14, 24, 14], conns: &[c([7, 0, 13], 1, 4, 7, 0, NO_POOL, 3, false)], boxes: &[], fires: &[] }, // city_center/walls/bottom_left_corner
    Tpl { kind: 3, n: 2, proc: 1, size: [14, 24, 14], conns: &[c([7, 0, 0], 0, 4, 8, 0, NO_POOL, 3, false)], boxes: &[], fires: &[] }, // city_center/walls/bottom_right_corner_1
    Tpl { kind: 3, n: 3, proc: 1, size: [14, 24, 14], conns: &[c([7, 0, 0], 0, 4, 8, 0, NO_POOL, 3, false)], boxes: &[], fires: &[] }, // city_center/walls/bottom_right_corner_2
    Tpl { kind: 2, n: 1, proc: 1, size: [18, 24, 14], conns: &[c([9, 0, 0], 0, 4, 0, 9, 5, 3, false), c([17, 0, 13], 1, 4, 3, 0, NO_POOL, 3, false)], boxes: &[], fires: &[] }, // city_center/walls/left
    Tpl { kind: 2, n: 2, proc: 1, size: [18, 24, 14], conns: &[c([0, 0, 0], 0, 4, 2, 0, NO_POOL, 2, false), c([8, 0, 13], 1, 4, 0, 9, 5, 3, false)], boxes: &[], fires: &[] }, // city_center/walls/right
    Tpl { kind: 1, n: 3, proc: 1, size: [14, 24, 41], conns: &[c([0, 0, 40], 2, 4, 4, 0, NO_POOL, 2, false), c([6, 0, 0], 0, 4, 0, 10, 1, 3, false), c([6, 0, 40], 1, 4, 0, 11, 1, 3, false), c([13, 0, 19], 3, 4, 0, 9, 5, 3, false)], boxes: &[], fires: &[] }, // city_center/walls/top
    Tpl { kind: 3, n: 4, proc: 1, size: [14, 24, 14], conns: &[c([6, 0, 0], 0, 4, 11, 0, NO_POOL, 3, false)], boxes: &[], fires: &[] }, // city_center/walls/top_right_corner
    Tpl { kind: 3, n: 5, proc: 1, size: [14, 24, 14], conns: &[c([6, 0, 13], 1, 4, 10, 0, NO_POOL, 3, false)], boxes: &[], fires: &[] }, // city_center/walls/top_left_corner
    Tpl { kind: 4, n: 1, proc: 1, size: [30, 15, 39], conns: &[c([0, 0, 19], 2, 4, 0, 12, 2, 4, false), c([19, 0, 0], 0, 4, 0, 9, 5, 2, false), c([19, 0, 38], 1, 4, 0, 9, 5, 2, false), c([29, 0, 19], 3, 4, 6, 0, NO_POOL, 4, false)], boxes: &[], fires: &[] }, // city/entrance/entrance_connector
    Tpl { kind: 5, n: 1, proc: 1, size: [35, 15, 39], conns: &[c([14, 0, 0], 0, 4, 0, 9, 5, 2, false), c([14, 0, 38], 1, 4, 0, 9, 5, 2, false), c([34, 0, 19], 3, 4, 12, 0, 2, 5, false)], boxes: &[], fires: &[] }, // city/entrance/entrance_path_1
    Tpl { kind: 5, n: 2, proc: 1, size: [35, 15, 39], conns: &[c([14, 0, 0], 0, 4, 0, 9, 5, 4, false), c([14, 0, 38], 1, 4, 0, 9, 5, 4, false), c([34, 0, 19], 3, 4, 12, 0, 2, 5, false)], boxes: &[], fires: &[] }, // city/entrance/entrance_path_2
    Tpl { kind: 5, n: 3, proc: 1, size: [35, 15, 39], conns: &[c([14, 0, 0], 0, 4, 0, 9, 5, 4, false), c([14, 0, 38], 1, 4, 0, 9, 5, 4, false), c([34, 0, 19], 3, 4, 12, 0, 2, 5, false)], boxes: &[], fires: &[] }, // city/entrance/entrance_path_3
    Tpl { kind: 5, n: 4, proc: 1, size: [35, 15, 39], conns: &[c([14, 0, 0], 0, 4, 0, 9, 5, 4, false), c([14, 0, 38], 1, 4, 0, 9, 5, 4, false), c([34, 0, 19], 3, 4, 12, 0, 2, 5, false)], boxes: &[], fires: &[] }, // city/entrance/entrance_path_4
    Tpl { kind: 5, n: 5, proc: 1, size: [35, 15, 39], conns: &[c([14, 0, 0], 0, 4, 0, 9, 5, 0, false), c([14, 0, 38], 1, 4, 0, 9, 5, 4, false), c([34, 0, 19], 3, 4, 12, 0, 2, 5, false)], boxes: &[], fires: &[] }, // city/entrance/entrance_path_5
    Tpl { kind: 22, n: 1, proc: 3, size: [1, 1, 1], conns: &[c([0, 0, 0], 5, 1, 13, 0, NO_POOL, 0, false)], boxes: &[], fires: &[] }, // sculk_patch_ancient_city
    Tpl { kind: 13, n: 1, proc: 1, size: [21, 12, 17], conns: &[c([0, 0, 8], 2, 4, 14, 0, NO_POOL, 1, false), c([10, 3, 10], 4, 2, 13, 13, 3, 2, false), c([11, 3, 2], 4, 0, 13, 13, 3, 2, false)], boxes: &[([4, 4, 15], 1), ([12, 4, 15], 1)], fires: &[] }, // structures/barracks
    Tpl { kind: 15, n: 1, proc: 1, size: [19, 10, 15], conns: &[c([12, 0, 6], 4, 2, 13, 13, 3, 2, false), c([18, 0, 7], 3, 4, 14, 0, NO_POOL, 1, false), c([5, 3, 1], 4, 2, 13, 13, 3, 2, false)], boxes: &[([14, 3, 11], 1)], fires: &[] }, // structures/chamber_1
    Tpl { kind: 15, n: 2, proc: 1, size: [12, 6, 11], conns: &[c([11, 0, 6], 3, 4, 14, 0, NO_POOL, 1, false), c([8, 1, 5], 4, 2, 13, 13, 3, 2, false)], boxes: &[([10, 2, 5], 1)], fires: &[] }, // structures/chamber_2
    Tpl { kind: 15, n: 3, proc: 1, size: [10, 6, 11], conns: &[c([4, 0, 7], 4, 0, 13, 13, 3, 2, false), c([9, 0, 5], 3, 4, 14, 0, NO_POOL, 1, false)], boxes: &[([7, 1, 5], 1)], fires: &[] }, // structures/chamber_3
    Tpl { kind: 19, n: 1, proc: 1, size: [29, 10, 37], conns: &[c([5, 0, 26], 4, 3, 13, 13, 3, 2, false), c([8, 0, 12], 4, 2, 13, 13, 3, 2, false), c([18, 0, 33], 4, 2, 13, 13, 3, 2, false), c([21, 0, 9], 4, 2, 13, 13, 3, 2, false), c([28, 0, 21], 3, 4, 14, 0, NO_POOL, 1, false)], boxes: &[([12, 1, 19], 1), ([21, 1, 18], 1), ([25, 1, 10], 1)], fires: &[] }, // structures/sauna_1
    Tpl { kind: 20, n: 1, proc: 1, size: [10, 8, 8], conns: &[c([0, 0, 3], 2, 4, 14, 0, NO_POOL, 1, false), c([0, 0, 5], 2, 4, 14, 0, NO_POOL, 1, false)], boxes: &[], fires: &[] }, // structures/small_statue
    Tpl { kind: 18, n: 1, proc: 1, size: [17, 5, 17], conns: &[c([0, 0, 7], 2, 4, 14, 0, NO_POOL, 6, false)], boxes: &[], fires: &[] }, // structures/large_ruin_1
    Tpl { kind: 21, n: 1, proc: 1, size: [17, 23, 17], conns: &[c([8, 0, 16], 1, 4, 14, 0, NO_POOL, 0, false)], boxes: &[([8, 16, 8], 1)], fires: &[] }, // structures/tall_ruin_1
    Tpl { kind: 21, n: 2, proc: 1, size: [17, 23, 17], conns: &[c([9, 0, 0], 0, 4, 14, 0, NO_POOL, 0, false)], boxes: &[([7, 1, 5], 1), ([13, 7, 9], 1)], fires: &[] }, // structures/tall_ruin_2
    Tpl { kind: 21, n: 3, proc: 1, size: [17, 23, 17], conns: &[c([8, 0, 16], 1, 4, 14, 0, NO_POOL, 0, false)], boxes: &[([10, 14, 7], 1)], fires: &[] }, // structures/tall_ruin_3
    Tpl { kind: 21, n: 4, proc: 1, size: [17, 23, 17], conns: &[c([9, 0, 0], 0, 4, 14, 0, NO_POOL, 0, false)], boxes: &[([8, 7, 13], 1)], fires: &[] }, // structures/tall_ruin_4
    Tpl { kind: 14, n: 1, proc: 1, size: [17, 5, 17], conns: &[c([0, 0, 7], 2, 4, 14, 0, NO_POOL, 6, false)], boxes: &[], fires: &[[10, 1, 8]] }, // structures/camp_1+structures/camp_2+structures/camp_3
    Tpl { kind: 18, n: 2, proc: 1, size: [8, 5, 13], conns: &[c([0, 0, 6], 2, 4, 14, 0, NO_POOL, 1, false)], boxes: &[], fires: &[] }, // structures/medium_ruin_1
    Tpl { kind: 18, n: 3, proc: 1, size: [16, 5, 11], conns: &[c([0, 0, 5], 2, 4, 14, 0, NO_POOL, 6, false)], boxes: &[], fires: &[] }, // structures/medium_ruin_2
    Tpl { kind: 18, n: 4, proc: 1, size: [7, 5, 8], conns: &[c([0, 0, 3], 2, 4, 14, 0, NO_POOL, 1, false)], boxes: &[], fires: &[] }, // structures/small_ruin_1
    Tpl { kind: 18, n: 5, proc: 1, size: [8, 5, 4], conns: &[c([0, 0, 2], 2, 4, 14, 0, NO_POOL, 6, false)], boxes: &[], fires: &[] }, // structures/small_ruin_2
    Tpl { kind: 17, n: 1, proc: 1, size: [6, 15, 6], conns: &[c([5, 0, 2], 3, 4, 14, 0, NO_POOL, 1, false)], boxes: &[], fires: &[] }, // structures/large_pillar_1
    Tpl { kind: 17, n: 2, proc: 1, size: [7, 11, 8], conns: &[c([6, 0, 3], 3, 4, 14, 0, NO_POOL, 1, false), c([6, 0, 4], 3, 4, 14, 0, NO_POOL, 1, false)], boxes: &[], fires: &[] }, // structures/medium_pillar_1
    Tpl { kind: 16, n: 1, proc: 3, size: [19, 10, 15], conns: &[c([12, 0, 6], 4, 2, 13, 13, 3, 2, false), c([18, 0, 7], 3, 4, 14, 0, NO_POOL, 1, false), c([5, 3, 1], 4, 2, 13, 13, 3, 2, false)], boxes: &[([12, 1, 7], 2)], fires: &[] }, // structures/ice_box_1
    Tpl { kind: 11, n: 1, proc: 2, size: [21, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 6, 4, false), c([10, 0, 0], 0, 4, 9, 9, 6, 4, false), c([10, 0, 20], 1, 4, 9, 9, 6, 4, false), c([20, 0, 10], 3, 4, 9, 9, 6, 4, false)], boxes: &[], fires: &[] }, // walls/intact_corner_wall_1
    Tpl { kind: 11, n: 2, proc: 2, size: [21, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 6, 4, false), c([10, 0, 20], 1, 4, 9, 9, 6, 4, false), c([20, 0, 10], 3, 4, 9, 9, 6, 4, false)], boxes: &[], fires: &[] }, // walls/intact_intersection_wall_1
    Tpl { kind: 11, n: 3, proc: 2, size: [21, 15, 21], conns: &[c([10, 0, 20], 1, 4, 9, 9, 6, 4, false), c([20, 0, 10], 3, 4, 9, 9, 6, 4, false)], boxes: &[], fires: &[] }, // walls/intact_lshape_wall_1
    Tpl { kind: 6, n: 1, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([8, 0, 20], 1, 4, 0, 14, 4, 1, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([17, 0, 10], 3, 4, 9, 9, 5, 4, false)], boxes: &[], fires: &[] }, // walls/intact_horizontal_wall_1
    Tpl { kind: 6, n: 2, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([8, 0, 20], 1, 4, 0, 14, 4, 1, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([17, 0, 10], 3, 4, 9, 9, 5, 4, false)], boxes: &[], fires: &[] }, // walls/intact_horizontal_wall_2
    Tpl { kind: 9, n: 1, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([9, 0, 20], 1, 4, 0, 14, 4, 1, false), c([17, 0, 10], 3, 4, 9, 9, 5, 4, false)], boxes: &[], fires: &[] }, // walls/intact_horizontal_wall_stairs_1
    Tpl { kind: 9, n: 2, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([9, 0, 20], 1, 4, 0, 14, 4, 8, false), c([17, 0, 10], 3, 4, 9, 9, 5, 4, false)], boxes: &[], fires: &[] }, // walls/intact_horizontal_wall_stairs_2
    Tpl { kind: 9, n: 3, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([6, 0, 20], 1, 4, 0, 14, 4, 1, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([9, 0, 20], 1, 4, 0, 14, 4, 1, false), c([17, 0, 10], 3, 4, 9, 9, 5, 4, false)], boxes: &[], fires: &[] }, // walls/intact_horizontal_wall_stairs_3
    Tpl { kind: 9, n: 4, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([9, 0, 20], 1, 4, 0, 14, 4, 8, false), c([17, 0, 10], 3, 4, 9, 9, 5, 4, false)], boxes: &[], fires: &[] }, // walls/intact_horizontal_wall_stairs_4
    Tpl { kind: 8, n: 1, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([9, 0, 20], 1, 4, 0, 14, 4, 1, false), c([17, 0, 10], 3, 4, 9, 9, 5, 4, false)], boxes: &[], fires: &[] }, // walls/intact_horizontal_wall_passage_1
    Tpl { kind: 12, n: 1, proc: 2, size: [21, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 6, 4, false), c([10, 0, 0], 0, 4, 9, 9, 6, 4, false), c([10, 0, 20], 1, 4, 9, 9, 6, 4, false), c([20, 0, 10], 3, 4, 9, 9, 6, 4, false)], boxes: &[], fires: &[] }, // walls/ruined_corner_wall_1
    Tpl { kind: 12, n: 2, proc: 2, size: [21, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 6, 4, false), c([10, 0, 0], 0, 4, 9, 9, 6, 4, false), c([10, 0, 20], 1, 4, 9, 9, 6, 4, false), c([20, 0, 10], 3, 4, 9, 9, 6, 4, false)], boxes: &[], fires: &[] }, // walls/ruined_corner_wall_2
    Tpl { kind: 10, n: 1, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([9, 0, 20], 1, 4, 0, 14, 4, 1, false), c([17, 0, 10], 3, 4, 9, 9, 5, 4, false)], boxes: &[], fires: &[] }, // walls/ruined_horizontal_wall_stairs_1
    Tpl { kind: 10, n: 2, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([9, 0, 20], 1, 4, 0, 14, 4, 8, false), c([17, 0, 10], 3, 4, 9, 9, 5, 4, false)], boxes: &[], fires: &[] }, // walls/ruined_horizontal_wall_stairs_2
    Tpl { kind: 10, n: 3, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([6, 0, 20], 1, 4, 0, 14, 4, 1, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([9, 0, 20], 1, 4, 0, 14, 4, 1, false), c([17, 0, 10], 3, 4, 9, 9, 5, 4, false)], boxes: &[], fires: &[] }, // walls/ruined_horizontal_wall_stairs_3
    Tpl { kind: 10, n: 4, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([9, 0, 20], 1, 4, 0, 14, 4, 8, false), c([17, 0, 10], 3, 4, 9, 9, 5, 4, false)], boxes: &[], fires: &[] }, // walls/ruined_horizontal_wall_stairs_4
    Tpl { kind: 7, n: 1, proc: 2, size: [18, 15, 21], conns: &[c([0, 0, 10], 2, 4, 9, 9, 5, 4, false), c([9, 0, 0], 0, 4, 0, 14, 4, 1, false), c([9, 0, 20], 1, 4, 0, 14, 4, 8, false)], boxes: &[], fires: &[] }, // walls/intact_horizontal_wall_bridge
];

/// Les reservoirs (centre, enceinte du centre, entree, plaques, maisons, murs, murs sans coins) : leurs gabarits et
/// leurs poids (`EMPTY` : rien), le repli vide.
pub const POOLS: [Pool; 7] = [
    Pool { entries: &[(0, 1), (1, 1), (2, 1)], fallback: NO_POOL },
    Pool { entries: &[(3, 1), (4, 1), (5, 1), (6, 1), (7, 1), (8, 1), (9, 1), (10, 1), (11, 1), (12, 1)], fallback: NO_POOL },
    Pool { entries: &[(13, 1), (14, 1), (15, 1), (16, 1), (17, 1), (18, 1)], fallback: NO_POOL },
    Pool { entries: &[(19, 6), (EMPTY, 1)], fallback: NO_POOL },
    Pool { entries: &[(EMPTY, 7), (20, 4), (21, 4), (22, 4), (23, 4), (24, 4), (25, 4), (26, 1), (27, 1), (28, 1), (29, 2), (30, 2), (31, 1), (32, 1), (33, 1), (34, 1), (35, 1), (36, 1), (37, 1), (38, 1)], fallback: NO_POOL },
    Pool { entries: &[(39, 1), (40, 1), (41, 1), (42, 1), (43, 1), (44, 1), (45, 1), (46, 1), (47, 4), (48, 3), (49, 1), (50, 1), (51, 2), (52, 2), (53, 3), (54, 3)], fallback: NO_POOL },
    Pool { entries: &[(42, 1), (43, 1), (44, 1), (45, 1), (46, 1), (47, 1), (55, 1)], fallback: NO_POOL },
];

// Les noms des connecteurs : 0 empty, 1 connect_bottom, 2 connect_right, 3 connect_left, 4 connect_top, 5 city_anchor, 6 entrance_start, 7 connect_bottom_left_corner, 8 connect_bottom_right_corner, 9 connect_wall, 10 connect_top_left_corner, 11 connect_top_right_corner, 12 entrance_middle, 13 bottom, 14 connect_structure.
