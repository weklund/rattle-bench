pub fn mix_364(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(381);
    acc = helper_364_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7188);
    acc = helper_364_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7189);
    acc = helper_364_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7190);
    acc = helper_364_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7191);
    acc = helper_364_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7192);
    acc = helper_364_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7193);
    acc = helper_364_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7194);
    acc = helper_364_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7195);
    acc = helper_364_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7196);
    acc = helper_364_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7197);
    acc = helper_364_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7198);
    acc = helper_364_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7199);
    acc = helper_364_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7200);
    acc = helper_364_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7201);
    acc = helper_364_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7202);
    acc = helper_364_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7203);
    acc = helper_364_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7204);
    acc = helper_364_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7205);
    acc = helper_364_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7206);
    acc = helper_364_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7207);
    acc = helper_364_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7208);
    acc = helper_364_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7209);
    acc = helper_364_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7210);
    acc = helper_364_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7211);
    acc = helper_364_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7212);
    acc = helper_364_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7213);
    acc = helper_364_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7214);
    acc = helper_364_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7215);
    acc = helper_364_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7216);
    acc = helper_364_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7217);
    acc = helper_364_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7218);
    acc = helper_364_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7219);
    acc = helper_364_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7220);
    acc = helper_364_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7221);
    acc = helper_364_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7222);
    acc = helper_364_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7223);
    acc
}

pub fn helper_364_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(364);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11284)
}

pub fn helper_364_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(365);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11285)
}

pub fn helper_364_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(366);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11286)
}

pub fn helper_364_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(367);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11287)
}

pub fn helper_364_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(368);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11288)
}

pub fn helper_364_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(369);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11289)
}

pub fn helper_364_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(370);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11290)
}

pub fn helper_364_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(371);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11291)
}

pub fn helper_364_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(372);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11292)
}

pub fn helper_364_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(373);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11293)
}

pub fn helper_364_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(374);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11294)
}

pub fn helper_364_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(375);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11295)
}

pub fn helper_364_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(376);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11296)
}

pub fn helper_364_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(377);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11297)
}

pub fn helper_364_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(378);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11298)
}

pub fn helper_364_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(379);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11299)
}

pub fn helper_364_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(380);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11300)
}

pub fn helper_364_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(381);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11301)
}

pub fn helper_364_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(382);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11302)
}

pub fn helper_364_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(383);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11303)
}

pub fn helper_364_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(384);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11304)
}

pub fn helper_364_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(385);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11305)
}

pub fn helper_364_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(386);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11306)
}

pub fn helper_364_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(387);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11307)
}

pub fn helper_364_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(388);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11308)
}

pub fn helper_364_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(389);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11309)
}

pub fn helper_364_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(390);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11310)
}

pub fn helper_364_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(391);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11311)
}

pub fn helper_364_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(392);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11312)
}

pub fn helper_364_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(393);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11313)
}

pub fn helper_364_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(394);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11314)
}

pub fn helper_364_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(395);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11315)
}

pub fn helper_364_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(396);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11316)
}

pub fn helper_364_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(397);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11317)
}

pub fn helper_364_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(398);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11318)
}

pub fn helper_364_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(399);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11319)
}
