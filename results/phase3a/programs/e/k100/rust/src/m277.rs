pub fn mix_277(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(294);
    acc = helper_277_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5709);
    acc = helper_277_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5710);
    acc = helper_277_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5711);
    acc = helper_277_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5712);
    acc = helper_277_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5713);
    acc = helper_277_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5714);
    acc = helper_277_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5715);
    acc = helper_277_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5716);
    acc = helper_277_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5717);
    acc = helper_277_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5718);
    acc = helper_277_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5719);
    acc = helper_277_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5720);
    acc = helper_277_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5721);
    acc = helper_277_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5722);
    acc = helper_277_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5723);
    acc = helper_277_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5724);
    acc = helper_277_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5725);
    acc = helper_277_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5726);
    acc = helper_277_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5727);
    acc = helper_277_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5728);
    acc = helper_277_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5729);
    acc = helper_277_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5730);
    acc = helper_277_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5731);
    acc = helper_277_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5732);
    acc = helper_277_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5733);
    acc = helper_277_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5734);
    acc = helper_277_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5735);
    acc = helper_277_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5736);
    acc = helper_277_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5737);
    acc = helper_277_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5738);
    acc = helper_277_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5739);
    acc = helper_277_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5740);
    acc = helper_277_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5741);
    acc = helper_277_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5742);
    acc = helper_277_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5743);
    acc = helper_277_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5744);
    acc
}

pub fn helper_277_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(277);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8587)
}

pub fn helper_277_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(278);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8588)
}

pub fn helper_277_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(279);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8589)
}

pub fn helper_277_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(280);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8590)
}

pub fn helper_277_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(281);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8591)
}

pub fn helper_277_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(282);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8592)
}

pub fn helper_277_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(283);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8593)
}

pub fn helper_277_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(284);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8594)
}

pub fn helper_277_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(285);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8595)
}

pub fn helper_277_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(286);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8596)
}

pub fn helper_277_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(287);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8597)
}

pub fn helper_277_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(288);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8598)
}

pub fn helper_277_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(289);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8599)
}

pub fn helper_277_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(290);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8600)
}

pub fn helper_277_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(291);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8601)
}

pub fn helper_277_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(292);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8602)
}

pub fn helper_277_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(293);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8603)
}

pub fn helper_277_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(294);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8604)
}

pub fn helper_277_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(295);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8605)
}

pub fn helper_277_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(296);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8606)
}

pub fn helper_277_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(297);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8607)
}

pub fn helper_277_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(298);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8608)
}

pub fn helper_277_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(299);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8609)
}

pub fn helper_277_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(300);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8610)
}

pub fn helper_277_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(301);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8611)
}

pub fn helper_277_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(302);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8612)
}

pub fn helper_277_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(303);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8613)
}

pub fn helper_277_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(304);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8614)
}

pub fn helper_277_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(305);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8615)
}

pub fn helper_277_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(306);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8616)
}

pub fn helper_277_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(307);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8617)
}

pub fn helper_277_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(308);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8618)
}

pub fn helper_277_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(309);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8619)
}

pub fn helper_277_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(310);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8620)
}

pub fn helper_277_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(311);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8621)
}

pub fn helper_277_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(312);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8622)
}
