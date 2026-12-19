pub fn mix_292(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(309);
    acc = helper_292_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5964);
    acc = helper_292_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5965);
    acc = helper_292_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5966);
    acc = helper_292_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5967);
    acc = helper_292_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5968);
    acc = helper_292_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5969);
    acc = helper_292_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5970);
    acc = helper_292_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5971);
    acc = helper_292_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5972);
    acc = helper_292_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5973);
    acc = helper_292_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5974);
    acc = helper_292_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5975);
    acc = helper_292_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5976);
    acc = helper_292_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5977);
    acc = helper_292_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5978);
    acc = helper_292_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5979);
    acc = helper_292_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5980);
    acc = helper_292_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5981);
    acc = helper_292_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5982);
    acc = helper_292_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5983);
    acc = helper_292_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5984);
    acc = helper_292_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5985);
    acc = helper_292_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5986);
    acc = helper_292_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5987);
    acc = helper_292_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5988);
    acc = helper_292_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5989);
    acc = helper_292_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5990);
    acc = helper_292_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5991);
    acc = helper_292_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5992);
    acc = helper_292_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5993);
    acc = helper_292_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5994);
    acc = helper_292_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5995);
    acc = helper_292_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5996);
    acc = helper_292_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5997);
    acc = helper_292_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5998);
    acc = helper_292_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5999);
    acc
}

pub fn helper_292_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(292);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9052)
}

pub fn helper_292_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(293);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9053)
}

pub fn helper_292_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(294);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9054)
}

pub fn helper_292_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(295);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9055)
}

pub fn helper_292_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(296);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9056)
}

pub fn helper_292_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(297);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9057)
}

pub fn helper_292_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(298);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9058)
}

pub fn helper_292_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(299);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9059)
}

pub fn helper_292_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(300);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9060)
}

pub fn helper_292_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(301);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9061)
}

pub fn helper_292_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(302);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9062)
}

pub fn helper_292_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(303);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9063)
}

pub fn helper_292_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(304);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9064)
}

pub fn helper_292_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(305);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9065)
}

pub fn helper_292_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(306);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9066)
}

pub fn helper_292_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(307);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9067)
}

pub fn helper_292_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(308);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9068)
}

pub fn helper_292_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(309);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9069)
}

pub fn helper_292_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(310);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9070)
}

pub fn helper_292_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(311);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9071)
}

pub fn helper_292_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(312);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9072)
}

pub fn helper_292_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(313);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9073)
}

pub fn helper_292_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(314);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9074)
}

pub fn helper_292_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(315);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9075)
}

pub fn helper_292_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(316);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9076)
}

pub fn helper_292_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(317);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9077)
}

pub fn helper_292_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(318);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9078)
}

pub fn helper_292_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(319);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9079)
}

pub fn helper_292_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(320);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9080)
}

pub fn helper_292_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(321);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9081)
}

pub fn helper_292_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(322);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9082)
}

pub fn helper_292_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(323);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9083)
}

pub fn helper_292_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(324);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9084)
}

pub fn helper_292_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(325);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9085)
}

pub fn helper_292_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(326);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9086)
}

pub fn helper_292_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(327);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9087)
}
