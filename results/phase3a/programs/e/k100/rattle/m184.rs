pub fn mix_184(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(201);
    acc = helper_184_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4128);
    acc = helper_184_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4129);
    acc = helper_184_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4130);
    acc = helper_184_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4131);
    acc = helper_184_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4132);
    acc = helper_184_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4133);
    acc = helper_184_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4134);
    acc = helper_184_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4135);
    acc = helper_184_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4136);
    acc = helper_184_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4137);
    acc = helper_184_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4138);
    acc = helper_184_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4139);
    acc = helper_184_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4140);
    acc = helper_184_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4141);
    acc = helper_184_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4142);
    acc = helper_184_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4143);
    acc = helper_184_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4144);
    acc = helper_184_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4145);
    acc = helper_184_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4146);
    acc = helper_184_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4147);
    acc = helper_184_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4148);
    acc = helper_184_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4149);
    acc = helper_184_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4150);
    acc = helper_184_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4151);
    acc = helper_184_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4152);
    acc = helper_184_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4153);
    acc = helper_184_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4154);
    acc = helper_184_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4155);
    acc = helper_184_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4156);
    acc = helper_184_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4157);
    acc = helper_184_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4158);
    acc = helper_184_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4159);
    acc = helper_184_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4160);
    acc = helper_184_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4161);
    acc = helper_184_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4162);
    acc = helper_184_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4163);
    acc
}

pub fn helper_184_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(184);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5704)
}

pub fn helper_184_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(185);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5705)
}

pub fn helper_184_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(186);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5706)
}

pub fn helper_184_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(187);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5707)
}

pub fn helper_184_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(188);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5708)
}

pub fn helper_184_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(189);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5709)
}

pub fn helper_184_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(190);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5710)
}

pub fn helper_184_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(191);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5711)
}

pub fn helper_184_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(192);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5712)
}

pub fn helper_184_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(193);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5713)
}

pub fn helper_184_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(194);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5714)
}

pub fn helper_184_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(195);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5715)
}

pub fn helper_184_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(196);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5716)
}

pub fn helper_184_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(197);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5717)
}

pub fn helper_184_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(198);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5718)
}

pub fn helper_184_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(199);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5719)
}

pub fn helper_184_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(200);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5720)
}

pub fn helper_184_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(201);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5721)
}

pub fn helper_184_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(202);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5722)
}

pub fn helper_184_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(203);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5723)
}

pub fn helper_184_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(204);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5724)
}

pub fn helper_184_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(205);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5725)
}

pub fn helper_184_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(206);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5726)
}

pub fn helper_184_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(207);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5727)
}

pub fn helper_184_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(208);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5728)
}

pub fn helper_184_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(209);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5729)
}

pub fn helper_184_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(210);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5730)
}

pub fn helper_184_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(211);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5731)
}

pub fn helper_184_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(212);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5732)
}

pub fn helper_184_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(213);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5733)
}

pub fn helper_184_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(214);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5734)
}

pub fn helper_184_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(215);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5735)
}

pub fn helper_184_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(216);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5736)
}

pub fn helper_184_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(217);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5737)
}

pub fn helper_184_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(218);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5738)
}

pub fn helper_184_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(219);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5739)
}
