pub fn mix_287(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(304);
    acc = helper_287_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5879);
    acc = helper_287_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5880);
    acc = helper_287_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5881);
    acc = helper_287_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5882);
    acc = helper_287_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5883);
    acc = helper_287_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5884);
    acc = helper_287_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5885);
    acc = helper_287_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5886);
    acc = helper_287_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5887);
    acc = helper_287_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5888);
    acc = helper_287_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5889);
    acc = helper_287_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5890);
    acc = helper_287_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5891);
    acc = helper_287_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5892);
    acc = helper_287_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5893);
    acc = helper_287_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5894);
    acc = helper_287_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5895);
    acc = helper_287_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5896);
    acc = helper_287_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5897);
    acc = helper_287_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5898);
    acc = helper_287_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5899);
    acc = helper_287_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5900);
    acc = helper_287_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5901);
    acc = helper_287_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5902);
    acc = helper_287_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5903);
    acc = helper_287_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5904);
    acc = helper_287_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5905);
    acc = helper_287_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5906);
    acc = helper_287_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5907);
    acc = helper_287_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5908);
    acc = helper_287_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5909);
    acc = helper_287_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5910);
    acc = helper_287_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5911);
    acc = helper_287_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5912);
    acc = helper_287_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5913);
    acc = helper_287_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5914);
    acc
}

pub fn helper_287_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(287);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8897)
}

pub fn helper_287_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(288);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8898)
}

pub fn helper_287_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(289);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8899)
}

pub fn helper_287_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(290);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8900)
}

pub fn helper_287_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(291);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8901)
}

pub fn helper_287_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(292);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8902)
}

pub fn helper_287_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(293);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8903)
}

pub fn helper_287_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(294);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8904)
}

pub fn helper_287_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(295);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8905)
}

pub fn helper_287_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(296);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8906)
}

pub fn helper_287_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(297);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8907)
}

pub fn helper_287_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(298);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8908)
}

pub fn helper_287_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(299);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8909)
}

pub fn helper_287_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(300);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8910)
}

pub fn helper_287_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(301);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8911)
}

pub fn helper_287_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(302);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8912)
}

pub fn helper_287_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(303);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8913)
}

pub fn helper_287_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(304);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8914)
}

pub fn helper_287_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(305);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8915)
}

pub fn helper_287_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(306);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8916)
}

pub fn helper_287_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(307);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8917)
}

pub fn helper_287_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(308);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8918)
}

pub fn helper_287_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(309);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8919)
}

pub fn helper_287_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(310);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8920)
}

pub fn helper_287_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(311);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8921)
}

pub fn helper_287_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(312);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8922)
}

pub fn helper_287_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(313);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8923)
}

pub fn helper_287_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(314);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8924)
}

pub fn helper_287_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(315);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8925)
}

pub fn helper_287_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(316);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8926)
}

pub fn helper_287_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(317);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8927)
}

pub fn helper_287_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(318);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8928)
}

pub fn helper_287_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(319);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8929)
}

pub fn helper_287_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(320);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8930)
}

pub fn helper_287_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(321);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8931)
}

pub fn helper_287_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(322);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8932)
}
