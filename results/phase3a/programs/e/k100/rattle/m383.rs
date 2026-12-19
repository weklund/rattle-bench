pub fn mix_383(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(400);
    acc = helper_383_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7511);
    acc = helper_383_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7512);
    acc = helper_383_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7513);
    acc = helper_383_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7514);
    acc = helper_383_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7515);
    acc = helper_383_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7516);
    acc = helper_383_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7517);
    acc = helper_383_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7518);
    acc = helper_383_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7519);
    acc = helper_383_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7520);
    acc = helper_383_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7521);
    acc = helper_383_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7522);
    acc = helper_383_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7523);
    acc = helper_383_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7524);
    acc = helper_383_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7525);
    acc = helper_383_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7526);
    acc = helper_383_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7527);
    acc = helper_383_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7528);
    acc = helper_383_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7529);
    acc = helper_383_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7530);
    acc = helper_383_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7531);
    acc = helper_383_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7532);
    acc = helper_383_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7533);
    acc = helper_383_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7534);
    acc = helper_383_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7535);
    acc = helper_383_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7536);
    acc = helper_383_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7537);
    acc = helper_383_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7538);
    acc = helper_383_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7539);
    acc = helper_383_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7540);
    acc = helper_383_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7541);
    acc = helper_383_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7542);
    acc = helper_383_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7543);
    acc = helper_383_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7544);
    acc = helper_383_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7545);
    acc = helper_383_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7546);
    acc
}

pub fn helper_383_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(383);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11873)
}

pub fn helper_383_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(384);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11874)
}

pub fn helper_383_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(385);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11875)
}

pub fn helper_383_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(386);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11876)
}

pub fn helper_383_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(387);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11877)
}

pub fn helper_383_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(388);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11878)
}

pub fn helper_383_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(389);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11879)
}

pub fn helper_383_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(390);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11880)
}

pub fn helper_383_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(391);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11881)
}

pub fn helper_383_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(392);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11882)
}

pub fn helper_383_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(393);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11883)
}

pub fn helper_383_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(394);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11884)
}

pub fn helper_383_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(395);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11885)
}

pub fn helper_383_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(396);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11886)
}

pub fn helper_383_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(397);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11887)
}

pub fn helper_383_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(398);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11888)
}

pub fn helper_383_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(399);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11889)
}

pub fn helper_383_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(400);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11890)
}

pub fn helper_383_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(401);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11891)
}

pub fn helper_383_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(402);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11892)
}

pub fn helper_383_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(403);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11893)
}

pub fn helper_383_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(404);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11894)
}

pub fn helper_383_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(405);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11895)
}

pub fn helper_383_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(406);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11896)
}

pub fn helper_383_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(407);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11897)
}

pub fn helper_383_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(408);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11898)
}

pub fn helper_383_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(409);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11899)
}

pub fn helper_383_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(410);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11900)
}

pub fn helper_383_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(411);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11901)
}

pub fn helper_383_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(412);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11902)
}

pub fn helper_383_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(413);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11903)
}

pub fn helper_383_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(414);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11904)
}

pub fn helper_383_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(415);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11905)
}

pub fn helper_383_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(416);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11906)
}

pub fn helper_383_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(417);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11907)
}

pub fn helper_383_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(418);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11908)
}
