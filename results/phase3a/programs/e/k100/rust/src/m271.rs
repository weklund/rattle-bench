pub fn mix_271(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(288);
    acc = helper_271_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5607);
    acc = helper_271_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5608);
    acc = helper_271_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5609);
    acc = helper_271_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5610);
    acc = helper_271_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5611);
    acc = helper_271_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5612);
    acc = helper_271_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5613);
    acc = helper_271_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5614);
    acc = helper_271_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5615);
    acc = helper_271_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5616);
    acc = helper_271_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5617);
    acc = helper_271_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5618);
    acc = helper_271_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5619);
    acc = helper_271_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5620);
    acc = helper_271_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5621);
    acc = helper_271_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5622);
    acc = helper_271_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5623);
    acc = helper_271_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5624);
    acc = helper_271_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5625);
    acc = helper_271_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5626);
    acc = helper_271_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5627);
    acc = helper_271_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5628);
    acc = helper_271_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5629);
    acc = helper_271_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5630);
    acc = helper_271_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5631);
    acc = helper_271_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5632);
    acc = helper_271_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5633);
    acc = helper_271_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5634);
    acc = helper_271_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5635);
    acc = helper_271_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5636);
    acc = helper_271_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5637);
    acc = helper_271_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5638);
    acc = helper_271_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5639);
    acc = helper_271_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5640);
    acc = helper_271_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5641);
    acc = helper_271_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5642);
    acc
}

pub fn helper_271_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(271);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8401)
}

pub fn helper_271_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(272);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8402)
}

pub fn helper_271_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(273);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8403)
}

pub fn helper_271_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(274);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8404)
}

pub fn helper_271_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(275);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8405)
}

pub fn helper_271_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(276);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8406)
}

pub fn helper_271_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(277);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8407)
}

pub fn helper_271_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(278);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8408)
}

pub fn helper_271_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(279);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8409)
}

pub fn helper_271_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(280);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8410)
}

pub fn helper_271_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(281);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8411)
}

pub fn helper_271_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(282);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8412)
}

pub fn helper_271_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(283);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8413)
}

pub fn helper_271_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(284);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8414)
}

pub fn helper_271_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(285);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8415)
}

pub fn helper_271_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(286);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8416)
}

pub fn helper_271_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(287);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8417)
}

pub fn helper_271_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(288);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8418)
}

pub fn helper_271_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(289);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8419)
}

pub fn helper_271_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(290);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8420)
}

pub fn helper_271_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(291);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8421)
}

pub fn helper_271_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(292);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8422)
}

pub fn helper_271_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(293);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8423)
}

pub fn helper_271_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(294);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8424)
}

pub fn helper_271_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(295);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8425)
}

pub fn helper_271_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(296);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8426)
}

pub fn helper_271_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(297);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8427)
}

pub fn helper_271_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(298);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8428)
}

pub fn helper_271_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(299);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8429)
}

pub fn helper_271_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(300);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8430)
}

pub fn helper_271_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(301);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8431)
}

pub fn helper_271_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(302);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8432)
}

pub fn helper_271_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(303);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8433)
}

pub fn helper_271_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(304);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8434)
}

pub fn helper_271_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(305);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8435)
}

pub fn helper_271_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(306);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8436)
}
