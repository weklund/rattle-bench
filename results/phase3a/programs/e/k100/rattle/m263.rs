pub fn mix_263(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(280);
    acc = helper_263_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5471);
    acc = helper_263_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5472);
    acc = helper_263_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5473);
    acc = helper_263_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5474);
    acc = helper_263_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5475);
    acc = helper_263_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5476);
    acc = helper_263_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5477);
    acc = helper_263_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5478);
    acc = helper_263_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5479);
    acc = helper_263_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5480);
    acc = helper_263_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5481);
    acc = helper_263_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5482);
    acc = helper_263_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5483);
    acc = helper_263_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5484);
    acc = helper_263_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5485);
    acc = helper_263_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5486);
    acc = helper_263_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5487);
    acc = helper_263_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5488);
    acc = helper_263_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5489);
    acc = helper_263_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5490);
    acc = helper_263_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5491);
    acc = helper_263_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5492);
    acc = helper_263_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5493);
    acc = helper_263_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5494);
    acc = helper_263_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5495);
    acc = helper_263_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5496);
    acc = helper_263_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5497);
    acc = helper_263_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5498);
    acc = helper_263_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5499);
    acc = helper_263_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5500);
    acc = helper_263_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5501);
    acc = helper_263_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5502);
    acc = helper_263_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5503);
    acc = helper_263_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5504);
    acc = helper_263_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5505);
    acc = helper_263_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5506);
    acc
}

pub fn helper_263_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(263);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8153)
}

pub fn helper_263_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(264);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8154)
}

pub fn helper_263_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(265);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8155)
}

pub fn helper_263_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(266);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8156)
}

pub fn helper_263_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(267);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8157)
}

pub fn helper_263_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(268);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8158)
}

pub fn helper_263_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(269);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8159)
}

pub fn helper_263_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(270);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8160)
}

pub fn helper_263_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(271);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8161)
}

pub fn helper_263_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(272);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8162)
}

pub fn helper_263_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(273);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8163)
}

pub fn helper_263_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(274);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8164)
}

pub fn helper_263_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(275);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8165)
}

pub fn helper_263_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(276);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8166)
}

pub fn helper_263_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(277);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8167)
}

pub fn helper_263_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(278);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8168)
}

pub fn helper_263_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(279);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8169)
}

pub fn helper_263_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(280);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8170)
}

pub fn helper_263_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(281);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8171)
}

pub fn helper_263_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(282);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8172)
}

pub fn helper_263_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(283);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8173)
}

pub fn helper_263_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(284);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8174)
}

pub fn helper_263_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(285);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8175)
}

pub fn helper_263_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(286);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8176)
}

pub fn helper_263_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(287);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8177)
}

pub fn helper_263_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(288);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8178)
}

pub fn helper_263_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(289);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8179)
}

pub fn helper_263_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(290);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8180)
}

pub fn helper_263_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(291);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8181)
}

pub fn helper_263_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(292);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8182)
}

pub fn helper_263_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(293);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8183)
}

pub fn helper_263_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(294);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8184)
}

pub fn helper_263_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(295);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8185)
}

pub fn helper_263_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(296);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8186)
}

pub fn helper_263_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(297);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8187)
}

pub fn helper_263_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(298);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8188)
}
