pub fn mix_262(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(279);
    acc = helper_262_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5454);
    acc = helper_262_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5455);
    acc = helper_262_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5456);
    acc = helper_262_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5457);
    acc = helper_262_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5458);
    acc = helper_262_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5459);
    acc = helper_262_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5460);
    acc = helper_262_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5461);
    acc = helper_262_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5462);
    acc = helper_262_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5463);
    acc = helper_262_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5464);
    acc = helper_262_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5465);
    acc = helper_262_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5466);
    acc = helper_262_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5467);
    acc = helper_262_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5468);
    acc = helper_262_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5469);
    acc = helper_262_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5470);
    acc = helper_262_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5471);
    acc = helper_262_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5472);
    acc = helper_262_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5473);
    acc = helper_262_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5474);
    acc = helper_262_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5475);
    acc = helper_262_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5476);
    acc = helper_262_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5477);
    acc = helper_262_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5478);
    acc = helper_262_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5479);
    acc = helper_262_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5480);
    acc = helper_262_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5481);
    acc = helper_262_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5482);
    acc = helper_262_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5483);
    acc = helper_262_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5484);
    acc = helper_262_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5485);
    acc = helper_262_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5486);
    acc = helper_262_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5487);
    acc = helper_262_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5488);
    acc = helper_262_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5489);
    acc
}

pub fn helper_262_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(262);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8122)
}

pub fn helper_262_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(263);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8123)
}

pub fn helper_262_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(264);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8124)
}

pub fn helper_262_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(265);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8125)
}

pub fn helper_262_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(266);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8126)
}

pub fn helper_262_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(267);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8127)
}

pub fn helper_262_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(268);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8128)
}

pub fn helper_262_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(269);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8129)
}

pub fn helper_262_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(270);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8130)
}

pub fn helper_262_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(271);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8131)
}

pub fn helper_262_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(272);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8132)
}

pub fn helper_262_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(273);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8133)
}

pub fn helper_262_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(274);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8134)
}

pub fn helper_262_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(275);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8135)
}

pub fn helper_262_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(276);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8136)
}

pub fn helper_262_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(277);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8137)
}

pub fn helper_262_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(278);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8138)
}

pub fn helper_262_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(279);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8139)
}

pub fn helper_262_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(280);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8140)
}

pub fn helper_262_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(281);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8141)
}

pub fn helper_262_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(282);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8142)
}

pub fn helper_262_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(283);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8143)
}

pub fn helper_262_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(284);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8144)
}

pub fn helper_262_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(285);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8145)
}

pub fn helper_262_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(286);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8146)
}

pub fn helper_262_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(287);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8147)
}

pub fn helper_262_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(288);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8148)
}

pub fn helper_262_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(289);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8149)
}

pub fn helper_262_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(290);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8150)
}

pub fn helper_262_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(291);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8151)
}

pub fn helper_262_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(292);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8152)
}

pub fn helper_262_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(293);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8153)
}

pub fn helper_262_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(294);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8154)
}

pub fn helper_262_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(295);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8155)
}

pub fn helper_262_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(296);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8156)
}

pub fn helper_262_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(297);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8157)
}
