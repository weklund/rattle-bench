pub fn mix_203(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(220);
    acc = helper_203_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4451);
    acc = helper_203_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4452);
    acc = helper_203_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4453);
    acc = helper_203_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4454);
    acc = helper_203_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4455);
    acc = helper_203_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4456);
    acc = helper_203_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4457);
    acc = helper_203_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4458);
    acc = helper_203_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4459);
    acc = helper_203_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4460);
    acc = helper_203_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4461);
    acc = helper_203_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4462);
    acc = helper_203_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4463);
    acc = helper_203_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4464);
    acc = helper_203_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4465);
    acc = helper_203_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4466);
    acc = helper_203_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4467);
    acc = helper_203_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4468);
    acc = helper_203_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4469);
    acc = helper_203_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4470);
    acc = helper_203_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4471);
    acc = helper_203_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4472);
    acc = helper_203_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4473);
    acc = helper_203_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4474);
    acc = helper_203_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4475);
    acc = helper_203_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4476);
    acc = helper_203_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4477);
    acc = helper_203_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4478);
    acc = helper_203_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4479);
    acc = helper_203_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4480);
    acc = helper_203_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4481);
    acc = helper_203_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4482);
    acc = helper_203_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4483);
    acc = helper_203_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4484);
    acc = helper_203_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4485);
    acc = helper_203_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4486);
    acc
}

pub fn helper_203_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(203);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6293)
}

pub fn helper_203_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(204);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6294)
}

pub fn helper_203_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(205);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6295)
}

pub fn helper_203_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(206);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6296)
}

pub fn helper_203_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(207);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6297)
}

pub fn helper_203_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(208);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6298)
}

pub fn helper_203_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(209);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6299)
}

pub fn helper_203_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(210);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6300)
}

pub fn helper_203_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(211);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6301)
}

pub fn helper_203_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(212);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6302)
}

pub fn helper_203_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(213);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6303)
}

pub fn helper_203_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(214);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6304)
}

pub fn helper_203_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(215);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6305)
}

pub fn helper_203_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(216);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6306)
}

pub fn helper_203_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(217);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6307)
}

pub fn helper_203_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(218);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6308)
}

pub fn helper_203_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(219);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6309)
}

pub fn helper_203_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(220);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6310)
}

pub fn helper_203_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(221);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6311)
}

pub fn helper_203_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(222);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6312)
}

pub fn helper_203_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(223);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6313)
}

pub fn helper_203_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(224);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6314)
}

pub fn helper_203_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(225);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6315)
}

pub fn helper_203_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(226);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6316)
}

pub fn helper_203_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(227);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6317)
}

pub fn helper_203_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(228);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6318)
}

pub fn helper_203_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(229);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6319)
}

pub fn helper_203_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(230);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6320)
}

pub fn helper_203_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(231);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6321)
}

pub fn helper_203_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(232);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6322)
}

pub fn helper_203_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(233);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6323)
}

pub fn helper_203_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(234);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6324)
}

pub fn helper_203_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(235);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6325)
}

pub fn helper_203_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(236);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6326)
}

pub fn helper_203_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(237);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6327)
}

pub fn helper_203_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(238);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6328)
}
