pub fn mix_278(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(295);
    acc = helper_278_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5726);
    acc = helper_278_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5727);
    acc = helper_278_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5728);
    acc = helper_278_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5729);
    acc = helper_278_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5730);
    acc = helper_278_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5731);
    acc = helper_278_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5732);
    acc = helper_278_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5733);
    acc = helper_278_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5734);
    acc = helper_278_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5735);
    acc = helper_278_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5736);
    acc = helper_278_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5737);
    acc = helper_278_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5738);
    acc = helper_278_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5739);
    acc = helper_278_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5740);
    acc = helper_278_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5741);
    acc = helper_278_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5742);
    acc = helper_278_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5743);
    acc = helper_278_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5744);
    acc = helper_278_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5745);
    acc = helper_278_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5746);
    acc = helper_278_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5747);
    acc = helper_278_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5748);
    acc = helper_278_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5749);
    acc = helper_278_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5750);
    acc = helper_278_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5751);
    acc = helper_278_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5752);
    acc = helper_278_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5753);
    acc = helper_278_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5754);
    acc = helper_278_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5755);
    acc = helper_278_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5756);
    acc = helper_278_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5757);
    acc = helper_278_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5758);
    acc = helper_278_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5759);
    acc = helper_278_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5760);
    acc = helper_278_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5761);
    acc
}

pub fn helper_278_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(278);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8618)
}

pub fn helper_278_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(279);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8619)
}

pub fn helper_278_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(280);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8620)
}

pub fn helper_278_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(281);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8621)
}

pub fn helper_278_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(282);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8622)
}

pub fn helper_278_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(283);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8623)
}

pub fn helper_278_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(284);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8624)
}

pub fn helper_278_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(285);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8625)
}

pub fn helper_278_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(286);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8626)
}

pub fn helper_278_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(287);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8627)
}

pub fn helper_278_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(288);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8628)
}

pub fn helper_278_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(289);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8629)
}

pub fn helper_278_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(290);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8630)
}

pub fn helper_278_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(291);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8631)
}

pub fn helper_278_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(292);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8632)
}

pub fn helper_278_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(293);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8633)
}

pub fn helper_278_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(294);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8634)
}

pub fn helper_278_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(295);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8635)
}

pub fn helper_278_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(296);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8636)
}

pub fn helper_278_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(297);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8637)
}

pub fn helper_278_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(298);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8638)
}

pub fn helper_278_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(299);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8639)
}

pub fn helper_278_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(300);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8640)
}

pub fn helper_278_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(301);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8641)
}

pub fn helper_278_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(302);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8642)
}

pub fn helper_278_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(303);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8643)
}

pub fn helper_278_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(304);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8644)
}

pub fn helper_278_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(305);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8645)
}

pub fn helper_278_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(306);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8646)
}

pub fn helper_278_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(307);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8647)
}

pub fn helper_278_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(308);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8648)
}

pub fn helper_278_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(309);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8649)
}

pub fn helper_278_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(310);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8650)
}

pub fn helper_278_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(311);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8651)
}

pub fn helper_278_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(312);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8652)
}

pub fn helper_278_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(313);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8653)
}
