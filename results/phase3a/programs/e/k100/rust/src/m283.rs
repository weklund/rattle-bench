pub fn mix_283(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(300);
    acc = helper_283_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5811);
    acc = helper_283_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5812);
    acc = helper_283_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5813);
    acc = helper_283_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5814);
    acc = helper_283_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5815);
    acc = helper_283_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5816);
    acc = helper_283_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5817);
    acc = helper_283_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5818);
    acc = helper_283_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5819);
    acc = helper_283_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5820);
    acc = helper_283_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5821);
    acc = helper_283_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5822);
    acc = helper_283_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5823);
    acc = helper_283_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5824);
    acc = helper_283_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5825);
    acc = helper_283_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5826);
    acc = helper_283_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5827);
    acc = helper_283_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5828);
    acc = helper_283_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5829);
    acc = helper_283_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5830);
    acc = helper_283_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5831);
    acc = helper_283_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5832);
    acc = helper_283_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5833);
    acc = helper_283_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5834);
    acc = helper_283_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5835);
    acc = helper_283_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5836);
    acc = helper_283_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5837);
    acc = helper_283_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5838);
    acc = helper_283_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5839);
    acc = helper_283_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5840);
    acc = helper_283_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5841);
    acc = helper_283_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5842);
    acc = helper_283_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5843);
    acc = helper_283_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5844);
    acc = helper_283_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5845);
    acc = helper_283_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5846);
    acc
}

pub fn helper_283_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(283);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8773)
}

pub fn helper_283_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(284);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8774)
}

pub fn helper_283_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(285);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8775)
}

pub fn helper_283_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(286);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8776)
}

pub fn helper_283_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(287);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8777)
}

pub fn helper_283_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(288);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8778)
}

pub fn helper_283_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(289);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8779)
}

pub fn helper_283_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(290);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8780)
}

pub fn helper_283_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(291);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8781)
}

pub fn helper_283_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(292);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8782)
}

pub fn helper_283_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(293);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8783)
}

pub fn helper_283_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(294);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8784)
}

pub fn helper_283_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(295);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8785)
}

pub fn helper_283_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(296);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8786)
}

pub fn helper_283_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(297);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8787)
}

pub fn helper_283_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(298);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8788)
}

pub fn helper_283_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(299);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8789)
}

pub fn helper_283_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(300);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8790)
}

pub fn helper_283_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(301);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8791)
}

pub fn helper_283_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(302);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8792)
}

pub fn helper_283_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(303);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8793)
}

pub fn helper_283_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(304);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8794)
}

pub fn helper_283_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(305);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8795)
}

pub fn helper_283_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(306);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8796)
}

pub fn helper_283_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(307);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8797)
}

pub fn helper_283_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(308);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8798)
}

pub fn helper_283_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(309);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8799)
}

pub fn helper_283_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(310);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8800)
}

pub fn helper_283_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(311);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8801)
}

pub fn helper_283_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(312);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8802)
}

pub fn helper_283_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(313);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8803)
}

pub fn helper_283_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(314);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8804)
}

pub fn helper_283_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(315);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8805)
}

pub fn helper_283_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(316);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8806)
}

pub fn helper_283_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(317);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8807)
}

pub fn helper_283_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(318);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8808)
}
