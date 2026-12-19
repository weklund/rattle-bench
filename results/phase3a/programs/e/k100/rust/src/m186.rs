pub fn mix_186(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(203);
    acc = helper_186_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4162);
    acc = helper_186_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4163);
    acc = helper_186_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4164);
    acc = helper_186_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4165);
    acc = helper_186_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4166);
    acc = helper_186_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4167);
    acc = helper_186_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4168);
    acc = helper_186_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4169);
    acc = helper_186_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4170);
    acc = helper_186_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4171);
    acc = helper_186_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4172);
    acc = helper_186_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4173);
    acc = helper_186_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4174);
    acc = helper_186_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4175);
    acc = helper_186_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4176);
    acc = helper_186_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4177);
    acc = helper_186_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4178);
    acc = helper_186_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4179);
    acc = helper_186_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4180);
    acc = helper_186_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4181);
    acc = helper_186_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4182);
    acc = helper_186_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4183);
    acc = helper_186_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4184);
    acc = helper_186_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4185);
    acc = helper_186_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4186);
    acc = helper_186_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4187);
    acc = helper_186_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4188);
    acc = helper_186_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4189);
    acc = helper_186_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4190);
    acc = helper_186_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4191);
    acc = helper_186_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4192);
    acc = helper_186_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4193);
    acc = helper_186_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4194);
    acc = helper_186_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4195);
    acc = helper_186_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4196);
    acc = helper_186_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4197);
    acc
}

pub fn helper_186_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(186);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5766)
}

pub fn helper_186_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(187);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5767)
}

pub fn helper_186_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(188);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5768)
}

pub fn helper_186_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(189);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5769)
}

pub fn helper_186_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(190);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5770)
}

pub fn helper_186_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(191);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5771)
}

pub fn helper_186_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(192);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5772)
}

pub fn helper_186_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(193);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5773)
}

pub fn helper_186_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(194);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5774)
}

pub fn helper_186_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(195);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5775)
}

pub fn helper_186_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(196);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5776)
}

pub fn helper_186_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(197);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5777)
}

pub fn helper_186_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(198);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5778)
}

pub fn helper_186_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(199);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5779)
}

pub fn helper_186_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(200);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5780)
}

pub fn helper_186_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(201);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5781)
}

pub fn helper_186_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(202);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5782)
}

pub fn helper_186_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(203);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5783)
}

pub fn helper_186_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(204);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5784)
}

pub fn helper_186_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(205);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5785)
}

pub fn helper_186_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(206);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5786)
}

pub fn helper_186_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(207);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5787)
}

pub fn helper_186_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(208);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5788)
}

pub fn helper_186_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(209);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5789)
}

pub fn helper_186_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(210);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5790)
}

pub fn helper_186_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(211);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5791)
}

pub fn helper_186_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(212);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5792)
}

pub fn helper_186_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(213);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5793)
}

pub fn helper_186_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(214);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5794)
}

pub fn helper_186_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(215);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5795)
}

pub fn helper_186_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(216);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5796)
}

pub fn helper_186_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(217);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5797)
}

pub fn helper_186_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(218);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5798)
}

pub fn helper_186_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(219);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5799)
}

pub fn helper_186_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(220);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5800)
}

pub fn helper_186_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(221);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5801)
}
