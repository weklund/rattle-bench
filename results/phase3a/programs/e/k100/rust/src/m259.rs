pub fn mix_259(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(276);
    acc = helper_259_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5403);
    acc = helper_259_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5404);
    acc = helper_259_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5405);
    acc = helper_259_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5406);
    acc = helper_259_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5407);
    acc = helper_259_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5408);
    acc = helper_259_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5409);
    acc = helper_259_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5410);
    acc = helper_259_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5411);
    acc = helper_259_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5412);
    acc = helper_259_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5413);
    acc = helper_259_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5414);
    acc = helper_259_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5415);
    acc = helper_259_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5416);
    acc = helper_259_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5417);
    acc = helper_259_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5418);
    acc = helper_259_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5419);
    acc = helper_259_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5420);
    acc = helper_259_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5421);
    acc = helper_259_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5422);
    acc = helper_259_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5423);
    acc = helper_259_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5424);
    acc = helper_259_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5425);
    acc = helper_259_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5426);
    acc = helper_259_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5427);
    acc = helper_259_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5428);
    acc = helper_259_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5429);
    acc = helper_259_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5430);
    acc = helper_259_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5431);
    acc = helper_259_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5432);
    acc = helper_259_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5433);
    acc = helper_259_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5434);
    acc = helper_259_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5435);
    acc = helper_259_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5436);
    acc = helper_259_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5437);
    acc = helper_259_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5438);
    acc
}

pub fn helper_259_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(259);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8029)
}

pub fn helper_259_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(260);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8030)
}

pub fn helper_259_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(261);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8031)
}

pub fn helper_259_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(262);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8032)
}

pub fn helper_259_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(263);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8033)
}

pub fn helper_259_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(264);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8034)
}

pub fn helper_259_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(265);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8035)
}

pub fn helper_259_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(266);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8036)
}

pub fn helper_259_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(267);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8037)
}

pub fn helper_259_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(268);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8038)
}

pub fn helper_259_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(269);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8039)
}

pub fn helper_259_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(270);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8040)
}

pub fn helper_259_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(271);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8041)
}

pub fn helper_259_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(272);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8042)
}

pub fn helper_259_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(273);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8043)
}

pub fn helper_259_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(274);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8044)
}

pub fn helper_259_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(275);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8045)
}

pub fn helper_259_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(276);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8046)
}

pub fn helper_259_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(277);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8047)
}

pub fn helper_259_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(278);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8048)
}

pub fn helper_259_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(279);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8049)
}

pub fn helper_259_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(280);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8050)
}

pub fn helper_259_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(281);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8051)
}

pub fn helper_259_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(282);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8052)
}

pub fn helper_259_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(283);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8053)
}

pub fn helper_259_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(284);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8054)
}

pub fn helper_259_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(285);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8055)
}

pub fn helper_259_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(286);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8056)
}

pub fn helper_259_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(287);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8057)
}

pub fn helper_259_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(288);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8058)
}

pub fn helper_259_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(289);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8059)
}

pub fn helper_259_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(290);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8060)
}

pub fn helper_259_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(291);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8061)
}

pub fn helper_259_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(292);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8062)
}

pub fn helper_259_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(293);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8063)
}

pub fn helper_259_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(294);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8064)
}
