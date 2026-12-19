pub fn mix_378(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(395);
    acc = helper_378_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7426);
    acc = helper_378_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7427);
    acc = helper_378_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7428);
    acc = helper_378_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7429);
    acc = helper_378_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7430);
    acc = helper_378_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7431);
    acc = helper_378_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7432);
    acc = helper_378_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7433);
    acc = helper_378_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7434);
    acc = helper_378_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7435);
    acc = helper_378_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7436);
    acc = helper_378_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7437);
    acc = helper_378_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7438);
    acc = helper_378_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7439);
    acc = helper_378_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7440);
    acc = helper_378_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7441);
    acc = helper_378_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7442);
    acc = helper_378_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7443);
    acc = helper_378_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7444);
    acc = helper_378_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7445);
    acc = helper_378_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7446);
    acc = helper_378_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7447);
    acc = helper_378_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7448);
    acc = helper_378_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7449);
    acc = helper_378_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7450);
    acc = helper_378_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7451);
    acc = helper_378_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7452);
    acc = helper_378_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7453);
    acc = helper_378_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7454);
    acc = helper_378_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7455);
    acc = helper_378_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7456);
    acc = helper_378_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7457);
    acc = helper_378_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7458);
    acc = helper_378_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7459);
    acc = helper_378_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7460);
    acc = helper_378_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7461);
    acc
}

pub fn helper_378_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(378);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11718)
}

pub fn helper_378_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(379);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11719)
}

pub fn helper_378_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(380);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11720)
}

pub fn helper_378_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(381);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11721)
}

pub fn helper_378_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(382);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11722)
}

pub fn helper_378_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(383);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11723)
}

pub fn helper_378_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(384);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11724)
}

pub fn helper_378_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(385);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11725)
}

pub fn helper_378_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(386);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11726)
}

pub fn helper_378_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(387);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11727)
}

pub fn helper_378_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(388);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11728)
}

pub fn helper_378_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(389);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11729)
}

pub fn helper_378_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(390);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11730)
}

pub fn helper_378_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(391);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11731)
}

pub fn helper_378_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(392);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11732)
}

pub fn helper_378_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(393);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11733)
}

pub fn helper_378_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(394);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11734)
}

pub fn helper_378_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(395);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11735)
}

pub fn helper_378_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(396);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11736)
}

pub fn helper_378_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(397);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11737)
}

pub fn helper_378_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(398);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11738)
}

pub fn helper_378_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(399);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11739)
}

pub fn helper_378_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(400);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11740)
}

pub fn helper_378_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(401);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11741)
}

pub fn helper_378_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(402);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11742)
}

pub fn helper_378_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(403);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11743)
}

pub fn helper_378_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(404);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11744)
}

pub fn helper_378_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(405);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11745)
}

pub fn helper_378_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(406);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11746)
}

pub fn helper_378_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(407);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11747)
}

pub fn helper_378_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(408);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11748)
}

pub fn helper_378_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(409);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11749)
}

pub fn helper_378_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(410);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11750)
}

pub fn helper_378_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(411);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11751)
}

pub fn helper_378_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(412);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11752)
}

pub fn helper_378_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(413);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11753)
}
