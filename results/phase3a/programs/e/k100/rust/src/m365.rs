pub fn mix_365(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(382);
    acc = helper_365_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7205);
    acc = helper_365_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7206);
    acc = helper_365_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7207);
    acc = helper_365_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7208);
    acc = helper_365_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7209);
    acc = helper_365_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7210);
    acc = helper_365_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7211);
    acc = helper_365_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7212);
    acc = helper_365_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7213);
    acc = helper_365_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7214);
    acc = helper_365_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7215);
    acc = helper_365_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7216);
    acc = helper_365_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7217);
    acc = helper_365_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7218);
    acc = helper_365_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7219);
    acc = helper_365_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7220);
    acc = helper_365_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7221);
    acc = helper_365_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7222);
    acc = helper_365_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7223);
    acc = helper_365_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7224);
    acc = helper_365_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7225);
    acc = helper_365_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7226);
    acc = helper_365_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7227);
    acc = helper_365_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7228);
    acc = helper_365_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7229);
    acc = helper_365_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7230);
    acc = helper_365_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7231);
    acc = helper_365_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7232);
    acc = helper_365_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7233);
    acc = helper_365_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7234);
    acc = helper_365_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7235);
    acc = helper_365_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7236);
    acc = helper_365_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7237);
    acc = helper_365_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7238);
    acc = helper_365_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7239);
    acc = helper_365_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7240);
    acc
}

pub fn helper_365_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(365);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11315)
}

pub fn helper_365_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(366);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11316)
}

pub fn helper_365_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(367);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11317)
}

pub fn helper_365_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(368);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11318)
}

pub fn helper_365_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(369);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11319)
}

pub fn helper_365_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(370);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11320)
}

pub fn helper_365_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(371);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11321)
}

pub fn helper_365_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(372);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11322)
}

pub fn helper_365_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(373);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11323)
}

pub fn helper_365_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(374);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11324)
}

pub fn helper_365_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(375);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11325)
}

pub fn helper_365_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(376);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11326)
}

pub fn helper_365_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(377);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11327)
}

pub fn helper_365_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(378);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11328)
}

pub fn helper_365_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(379);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11329)
}

pub fn helper_365_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(380);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11330)
}

pub fn helper_365_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(381);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11331)
}

pub fn helper_365_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(382);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11332)
}

pub fn helper_365_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(383);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11333)
}

pub fn helper_365_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(384);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11334)
}

pub fn helper_365_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(385);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11335)
}

pub fn helper_365_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(386);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11336)
}

pub fn helper_365_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(387);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11337)
}

pub fn helper_365_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(388);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11338)
}

pub fn helper_365_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(389);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11339)
}

pub fn helper_365_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(390);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11340)
}

pub fn helper_365_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(391);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11341)
}

pub fn helper_365_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(392);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11342)
}

pub fn helper_365_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(393);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11343)
}

pub fn helper_365_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(394);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11344)
}

pub fn helper_365_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(395);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11345)
}

pub fn helper_365_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(396);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11346)
}

pub fn helper_365_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(397);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11347)
}

pub fn helper_365_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(398);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11348)
}

pub fn helper_365_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(399);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11349)
}

pub fn helper_365_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(400);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11350)
}
