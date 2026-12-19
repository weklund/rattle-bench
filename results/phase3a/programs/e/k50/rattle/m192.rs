pub fn mix_192(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(209);
    acc = helper_192_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4264);
    acc = helper_192_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4265);
    acc = helper_192_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4266);
    acc = helper_192_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4267);
    acc = helper_192_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4268);
    acc = helper_192_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4269);
    acc = helper_192_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4270);
    acc = helper_192_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4271);
    acc = helper_192_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4272);
    acc = helper_192_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4273);
    acc = helper_192_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4274);
    acc = helper_192_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4275);
    acc = helper_192_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4276);
    acc = helper_192_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4277);
    acc = helper_192_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4278);
    acc = helper_192_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4279);
    acc = helper_192_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4280);
    acc = helper_192_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4281);
    acc = helper_192_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4282);
    acc = helper_192_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4283);
    acc = helper_192_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4284);
    acc = helper_192_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4285);
    acc = helper_192_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4286);
    acc = helper_192_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4287);
    acc = helper_192_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4288);
    acc = helper_192_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4289);
    acc = helper_192_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4290);
    acc = helper_192_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4291);
    acc = helper_192_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4292);
    acc = helper_192_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4293);
    acc = helper_192_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4294);
    acc = helper_192_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4295);
    acc = helper_192_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4296);
    acc = helper_192_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4297);
    acc = helper_192_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4298);
    acc = helper_192_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4299);
    acc
}

pub fn helper_192_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(192);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5952)
}

pub fn helper_192_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(193);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5953)
}

pub fn helper_192_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(194);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5954)
}

pub fn helper_192_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(195);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5955)
}

pub fn helper_192_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(196);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5956)
}

pub fn helper_192_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(197);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5957)
}

pub fn helper_192_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(198);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5958)
}

pub fn helper_192_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(199);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5959)
}

pub fn helper_192_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(200);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5960)
}

pub fn helper_192_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(201);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5961)
}

pub fn helper_192_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(202);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5962)
}

pub fn helper_192_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(203);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5963)
}

pub fn helper_192_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(204);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5964)
}

pub fn helper_192_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(205);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5965)
}

pub fn helper_192_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(206);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5966)
}

pub fn helper_192_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(207);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5967)
}

pub fn helper_192_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(208);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5968)
}

pub fn helper_192_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(209);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5969)
}

pub fn helper_192_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(210);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5970)
}

pub fn helper_192_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(211);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5971)
}

pub fn helper_192_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(212);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5972)
}

pub fn helper_192_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(213);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 5973)
}

pub fn helper_192_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(214);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 5974)
}

pub fn helper_192_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(215);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 5975)
}

pub fn helper_192_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(216);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 5976)
}

pub fn helper_192_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(217);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 5977)
}

pub fn helper_192_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(218);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 5978)
}

pub fn helper_192_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(219);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 5979)
}

pub fn helper_192_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(220);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 5980)
}

pub fn helper_192_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(221);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 5981)
}

pub fn helper_192_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(222);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 5982)
}

pub fn helper_192_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(223);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 5983)
}

pub fn helper_192_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(224);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 5984)
}

pub fn helper_192_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(225);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 5985)
}

pub fn helper_192_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(226);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 5986)
}

pub fn helper_192_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(227);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 5987)
}
