pub fn mix_264(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(281);
    acc = helper_264_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5488);
    acc = helper_264_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5489);
    acc = helper_264_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5490);
    acc = helper_264_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5491);
    acc = helper_264_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5492);
    acc = helper_264_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5493);
    acc = helper_264_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5494);
    acc = helper_264_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5495);
    acc = helper_264_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5496);
    acc = helper_264_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5497);
    acc = helper_264_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5498);
    acc = helper_264_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5499);
    acc = helper_264_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5500);
    acc = helper_264_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5501);
    acc = helper_264_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5502);
    acc = helper_264_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5503);
    acc = helper_264_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5504);
    acc = helper_264_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5505);
    acc = helper_264_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5506);
    acc = helper_264_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5507);
    acc = helper_264_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5508);
    acc = helper_264_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5509);
    acc = helper_264_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5510);
    acc = helper_264_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5511);
    acc = helper_264_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5512);
    acc = helper_264_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5513);
    acc = helper_264_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5514);
    acc = helper_264_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5515);
    acc = helper_264_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5516);
    acc = helper_264_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5517);
    acc = helper_264_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5518);
    acc = helper_264_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5519);
    acc = helper_264_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5520);
    acc = helper_264_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5521);
    acc = helper_264_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5522);
    acc = helper_264_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5523);
    acc
}

pub fn helper_264_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(264);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8184)
}

pub fn helper_264_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(265);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8185)
}

pub fn helper_264_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(266);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8186)
}

pub fn helper_264_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(267);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8187)
}

pub fn helper_264_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(268);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8188)
}

pub fn helper_264_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(269);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8189)
}

pub fn helper_264_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(270);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8190)
}

pub fn helper_264_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(271);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8191)
}

pub fn helper_264_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(272);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8192)
}

pub fn helper_264_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(273);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8193)
}

pub fn helper_264_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(274);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8194)
}

pub fn helper_264_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(275);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8195)
}

pub fn helper_264_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(276);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8196)
}

pub fn helper_264_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(277);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8197)
}

pub fn helper_264_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(278);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8198)
}

pub fn helper_264_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(279);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8199)
}

pub fn helper_264_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(280);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8200)
}

pub fn helper_264_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(281);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8201)
}

pub fn helper_264_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(282);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8202)
}

pub fn helper_264_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(283);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8203)
}

pub fn helper_264_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(284);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8204)
}

pub fn helper_264_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(285);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8205)
}

pub fn helper_264_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(286);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8206)
}

pub fn helper_264_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(287);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8207)
}

pub fn helper_264_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(288);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8208)
}

pub fn helper_264_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(289);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8209)
}

pub fn helper_264_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(290);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8210)
}

pub fn helper_264_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(291);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8211)
}

pub fn helper_264_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(292);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8212)
}

pub fn helper_264_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(293);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8213)
}

pub fn helper_264_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(294);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8214)
}

pub fn helper_264_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(295);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8215)
}

pub fn helper_264_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(296);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8216)
}

pub fn helper_264_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(297);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8217)
}

pub fn helper_264_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(298);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8218)
}

pub fn helper_264_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(299);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8219)
}
