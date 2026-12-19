pub fn mix_376(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(393);
    acc = helper_376_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7392);
    acc = helper_376_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7393);
    acc = helper_376_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7394);
    acc = helper_376_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7395);
    acc = helper_376_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7396);
    acc = helper_376_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7397);
    acc = helper_376_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7398);
    acc = helper_376_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7399);
    acc = helper_376_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7400);
    acc = helper_376_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7401);
    acc = helper_376_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7402);
    acc = helper_376_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7403);
    acc = helper_376_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7404);
    acc = helper_376_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7405);
    acc = helper_376_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7406);
    acc = helper_376_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7407);
    acc = helper_376_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7408);
    acc = helper_376_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7409);
    acc = helper_376_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7410);
    acc = helper_376_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7411);
    acc = helper_376_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7412);
    acc = helper_376_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7413);
    acc = helper_376_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7414);
    acc = helper_376_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7415);
    acc = helper_376_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7416);
    acc = helper_376_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7417);
    acc = helper_376_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7418);
    acc = helper_376_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7419);
    acc = helper_376_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7420);
    acc = helper_376_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7421);
    acc = helper_376_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7422);
    acc = helper_376_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7423);
    acc = helper_376_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7424);
    acc = helper_376_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7425);
    acc = helper_376_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7426);
    acc = helper_376_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7427);
    acc
}

pub fn helper_376_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(376);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11656)
}

pub fn helper_376_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(377);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11657)
}

pub fn helper_376_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(378);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11658)
}

pub fn helper_376_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(379);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11659)
}

pub fn helper_376_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(380);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11660)
}

pub fn helper_376_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(381);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11661)
}

pub fn helper_376_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(382);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11662)
}

pub fn helper_376_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(383);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11663)
}

pub fn helper_376_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(384);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11664)
}

pub fn helper_376_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(385);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11665)
}

pub fn helper_376_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(386);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11666)
}

pub fn helper_376_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(387);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11667)
}

pub fn helper_376_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(388);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11668)
}

pub fn helper_376_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(389);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11669)
}

pub fn helper_376_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(390);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11670)
}

pub fn helper_376_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(391);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11671)
}

pub fn helper_376_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(392);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11672)
}

pub fn helper_376_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(393);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11673)
}

pub fn helper_376_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(394);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11674)
}

pub fn helper_376_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(395);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11675)
}

pub fn helper_376_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(396);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11676)
}

pub fn helper_376_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(397);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11677)
}

pub fn helper_376_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(398);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11678)
}

pub fn helper_376_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(399);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11679)
}

pub fn helper_376_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(400);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11680)
}

pub fn helper_376_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(401);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11681)
}

pub fn helper_376_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(402);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11682)
}

pub fn helper_376_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(403);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11683)
}

pub fn helper_376_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(404);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11684)
}

pub fn helper_376_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(405);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11685)
}

pub fn helper_376_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(406);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11686)
}

pub fn helper_376_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(407);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11687)
}

pub fn helper_376_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(408);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11688)
}

pub fn helper_376_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(409);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11689)
}

pub fn helper_376_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(410);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11690)
}

pub fn helper_376_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(411);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11691)
}
