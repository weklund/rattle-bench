pub fn mix_275(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(292);
    acc = helper_275_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5675);
    acc = helper_275_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5676);
    acc = helper_275_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5677);
    acc = helper_275_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5678);
    acc = helper_275_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5679);
    acc = helper_275_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5680);
    acc = helper_275_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5681);
    acc = helper_275_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5682);
    acc = helper_275_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5683);
    acc = helper_275_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5684);
    acc = helper_275_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5685);
    acc = helper_275_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5686);
    acc = helper_275_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5687);
    acc = helper_275_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5688);
    acc = helper_275_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5689);
    acc = helper_275_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5690);
    acc = helper_275_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5691);
    acc = helper_275_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5692);
    acc = helper_275_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5693);
    acc = helper_275_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5694);
    acc = helper_275_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5695);
    acc = helper_275_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5696);
    acc = helper_275_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5697);
    acc = helper_275_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5698);
    acc = helper_275_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5699);
    acc = helper_275_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5700);
    acc = helper_275_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5701);
    acc = helper_275_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5702);
    acc = helper_275_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5703);
    acc = helper_275_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5704);
    acc = helper_275_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5705);
    acc = helper_275_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5706);
    acc = helper_275_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5707);
    acc = helper_275_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5708);
    acc = helper_275_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5709);
    acc = helper_275_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5710);
    acc
}

pub fn helper_275_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(275);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8525)
}

pub fn helper_275_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(276);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8526)
}

pub fn helper_275_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(277);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8527)
}

pub fn helper_275_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(278);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8528)
}

pub fn helper_275_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(279);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8529)
}

pub fn helper_275_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(280);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8530)
}

pub fn helper_275_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(281);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8531)
}

pub fn helper_275_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(282);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8532)
}

pub fn helper_275_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(283);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8533)
}

pub fn helper_275_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(284);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8534)
}

pub fn helper_275_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(285);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8535)
}

pub fn helper_275_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(286);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8536)
}

pub fn helper_275_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(287);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8537)
}

pub fn helper_275_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(288);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8538)
}

pub fn helper_275_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(289);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8539)
}

pub fn helper_275_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(290);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8540)
}

pub fn helper_275_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(291);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8541)
}

pub fn helper_275_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(292);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8542)
}

pub fn helper_275_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(293);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8543)
}

pub fn helper_275_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(294);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8544)
}

pub fn helper_275_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(295);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8545)
}

pub fn helper_275_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(296);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8546)
}

pub fn helper_275_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(297);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8547)
}

pub fn helper_275_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(298);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8548)
}

pub fn helper_275_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(299);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8549)
}

pub fn helper_275_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(300);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8550)
}

pub fn helper_275_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(301);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8551)
}

pub fn helper_275_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(302);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8552)
}

pub fn helper_275_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(303);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8553)
}

pub fn helper_275_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(304);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8554)
}

pub fn helper_275_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(305);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8555)
}

pub fn helper_275_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(306);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8556)
}

pub fn helper_275_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(307);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8557)
}

pub fn helper_275_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(308);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8558)
}

pub fn helper_275_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(309);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8559)
}

pub fn helper_275_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(310);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8560)
}
