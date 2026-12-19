pub fn mix_267(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(284);
    acc = helper_267_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5539);
    acc = helper_267_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5540);
    acc = helper_267_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5541);
    acc = helper_267_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5542);
    acc = helper_267_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5543);
    acc = helper_267_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5544);
    acc = helper_267_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5545);
    acc = helper_267_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5546);
    acc = helper_267_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5547);
    acc = helper_267_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5548);
    acc = helper_267_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5549);
    acc = helper_267_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5550);
    acc = helper_267_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5551);
    acc = helper_267_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5552);
    acc = helper_267_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5553);
    acc = helper_267_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5554);
    acc = helper_267_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5555);
    acc = helper_267_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5556);
    acc = helper_267_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5557);
    acc = helper_267_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5558);
    acc = helper_267_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5559);
    acc = helper_267_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5560);
    acc = helper_267_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5561);
    acc = helper_267_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5562);
    acc = helper_267_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5563);
    acc = helper_267_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5564);
    acc = helper_267_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5565);
    acc = helper_267_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5566);
    acc = helper_267_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5567);
    acc = helper_267_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5568);
    acc = helper_267_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5569);
    acc = helper_267_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5570);
    acc = helper_267_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5571);
    acc = helper_267_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5572);
    acc = helper_267_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5573);
    acc = helper_267_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5574);
    acc
}

pub fn helper_267_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(267);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8277)
}

pub fn helper_267_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(268);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8278)
}

pub fn helper_267_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(269);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8279)
}

pub fn helper_267_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(270);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8280)
}

pub fn helper_267_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(271);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8281)
}

pub fn helper_267_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(272);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8282)
}

pub fn helper_267_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(273);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8283)
}

pub fn helper_267_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(274);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8284)
}

pub fn helper_267_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(275);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8285)
}

pub fn helper_267_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(276);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8286)
}

pub fn helper_267_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(277);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8287)
}

pub fn helper_267_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(278);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8288)
}

pub fn helper_267_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(279);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8289)
}

pub fn helper_267_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(280);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8290)
}

pub fn helper_267_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(281);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8291)
}

pub fn helper_267_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(282);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8292)
}

pub fn helper_267_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(283);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8293)
}

pub fn helper_267_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(284);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8294)
}

pub fn helper_267_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(285);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8295)
}

pub fn helper_267_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(286);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8296)
}

pub fn helper_267_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(287);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8297)
}

pub fn helper_267_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(288);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8298)
}

pub fn helper_267_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(289);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8299)
}

pub fn helper_267_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(290);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8300)
}

pub fn helper_267_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(291);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8301)
}

pub fn helper_267_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(292);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8302)
}

pub fn helper_267_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(293);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8303)
}

pub fn helper_267_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(294);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8304)
}

pub fn helper_267_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(295);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8305)
}

pub fn helper_267_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(296);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8306)
}

pub fn helper_267_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(297);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8307)
}

pub fn helper_267_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(298);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8308)
}

pub fn helper_267_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(299);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8309)
}

pub fn helper_267_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(300);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8310)
}

pub fn helper_267_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(301);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8311)
}

pub fn helper_267_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(302);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8312)
}
