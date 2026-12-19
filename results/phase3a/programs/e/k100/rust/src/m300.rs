pub fn mix_300(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(317);
    acc = helper_300_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6100);
    acc = helper_300_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6101);
    acc = helper_300_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6102);
    acc = helper_300_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6103);
    acc = helper_300_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6104);
    acc = helper_300_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6105);
    acc = helper_300_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6106);
    acc = helper_300_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6107);
    acc = helper_300_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6108);
    acc = helper_300_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6109);
    acc = helper_300_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6110);
    acc = helper_300_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6111);
    acc = helper_300_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6112);
    acc = helper_300_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6113);
    acc = helper_300_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6114);
    acc = helper_300_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6115);
    acc = helper_300_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6116);
    acc = helper_300_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6117);
    acc = helper_300_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6118);
    acc = helper_300_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6119);
    acc = helper_300_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6120);
    acc = helper_300_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6121);
    acc = helper_300_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6122);
    acc = helper_300_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6123);
    acc = helper_300_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6124);
    acc = helper_300_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6125);
    acc = helper_300_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6126);
    acc = helper_300_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6127);
    acc = helper_300_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6128);
    acc = helper_300_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6129);
    acc = helper_300_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6130);
    acc = helper_300_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6131);
    acc = helper_300_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6132);
    acc = helper_300_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6133);
    acc = helper_300_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6134);
    acc = helper_300_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6135);
    acc
}

pub fn helper_300_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(300);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9300)
}

pub fn helper_300_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(301);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9301)
}

pub fn helper_300_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(302);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9302)
}

pub fn helper_300_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(303);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9303)
}

pub fn helper_300_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(304);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9304)
}

pub fn helper_300_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(305);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9305)
}

pub fn helper_300_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(306);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9306)
}

pub fn helper_300_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(307);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9307)
}

pub fn helper_300_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(308);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9308)
}

pub fn helper_300_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(309);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9309)
}

pub fn helper_300_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(310);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9310)
}

pub fn helper_300_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(311);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9311)
}

pub fn helper_300_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(312);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9312)
}

pub fn helper_300_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(313);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9313)
}

pub fn helper_300_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(314);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9314)
}

pub fn helper_300_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(315);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9315)
}

pub fn helper_300_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(316);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9316)
}

pub fn helper_300_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(317);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9317)
}

pub fn helper_300_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(318);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9318)
}

pub fn helper_300_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(319);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9319)
}

pub fn helper_300_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(320);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9320)
}

pub fn helper_300_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(321);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9321)
}

pub fn helper_300_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(322);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9322)
}

pub fn helper_300_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(323);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9323)
}

pub fn helper_300_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(324);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9324)
}

pub fn helper_300_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(325);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9325)
}

pub fn helper_300_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(326);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9326)
}

pub fn helper_300_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(327);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9327)
}

pub fn helper_300_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(328);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9328)
}

pub fn helper_300_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(329);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9329)
}

pub fn helper_300_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(330);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9330)
}

pub fn helper_300_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(331);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9331)
}

pub fn helper_300_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(332);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9332)
}

pub fn helper_300_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(333);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9333)
}

pub fn helper_300_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(334);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9334)
}

pub fn helper_300_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(335);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9335)
}
