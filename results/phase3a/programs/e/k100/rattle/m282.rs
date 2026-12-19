pub fn mix_282(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(299);
    acc = helper_282_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5794);
    acc = helper_282_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5795);
    acc = helper_282_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5796);
    acc = helper_282_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5797);
    acc = helper_282_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5798);
    acc = helper_282_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5799);
    acc = helper_282_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5800);
    acc = helper_282_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5801);
    acc = helper_282_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5802);
    acc = helper_282_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5803);
    acc = helper_282_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5804);
    acc = helper_282_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5805);
    acc = helper_282_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5806);
    acc = helper_282_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5807);
    acc = helper_282_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5808);
    acc = helper_282_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5809);
    acc = helper_282_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5810);
    acc = helper_282_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5811);
    acc = helper_282_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5812);
    acc = helper_282_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5813);
    acc = helper_282_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5814);
    acc = helper_282_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5815);
    acc = helper_282_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5816);
    acc = helper_282_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5817);
    acc = helper_282_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5818);
    acc = helper_282_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5819);
    acc = helper_282_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5820);
    acc = helper_282_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5821);
    acc = helper_282_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5822);
    acc = helper_282_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5823);
    acc = helper_282_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5824);
    acc = helper_282_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5825);
    acc = helper_282_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5826);
    acc = helper_282_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5827);
    acc = helper_282_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5828);
    acc = helper_282_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5829);
    acc
}

pub fn helper_282_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(282);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8742)
}

pub fn helper_282_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(283);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8743)
}

pub fn helper_282_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(284);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8744)
}

pub fn helper_282_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(285);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8745)
}

pub fn helper_282_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(286);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8746)
}

pub fn helper_282_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(287);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8747)
}

pub fn helper_282_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(288);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8748)
}

pub fn helper_282_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(289);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8749)
}

pub fn helper_282_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(290);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8750)
}

pub fn helper_282_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(291);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8751)
}

pub fn helper_282_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(292);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8752)
}

pub fn helper_282_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(293);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8753)
}

pub fn helper_282_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(294);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8754)
}

pub fn helper_282_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(295);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8755)
}

pub fn helper_282_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(296);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8756)
}

pub fn helper_282_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(297);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8757)
}

pub fn helper_282_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(298);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8758)
}

pub fn helper_282_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(299);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8759)
}

pub fn helper_282_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(300);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8760)
}

pub fn helper_282_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(301);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8761)
}

pub fn helper_282_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(302);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8762)
}

pub fn helper_282_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(303);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8763)
}

pub fn helper_282_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(304);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8764)
}

pub fn helper_282_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(305);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8765)
}

pub fn helper_282_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(306);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8766)
}

pub fn helper_282_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(307);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8767)
}

pub fn helper_282_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(308);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8768)
}

pub fn helper_282_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(309);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8769)
}

pub fn helper_282_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(310);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8770)
}

pub fn helper_282_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(311);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8771)
}

pub fn helper_282_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(312);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8772)
}

pub fn helper_282_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(313);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8773)
}

pub fn helper_282_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(314);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8774)
}

pub fn helper_282_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(315);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8775)
}

pub fn helper_282_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(316);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8776)
}

pub fn helper_282_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(317);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8777)
}
