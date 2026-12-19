pub fn mix_205(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(222);
    acc = helper_205_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4485);
    acc = helper_205_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4486);
    acc = helper_205_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4487);
    acc = helper_205_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4488);
    acc = helper_205_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4489);
    acc = helper_205_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4490);
    acc = helper_205_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4491);
    acc = helper_205_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4492);
    acc = helper_205_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4493);
    acc = helper_205_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4494);
    acc = helper_205_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4495);
    acc = helper_205_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4496);
    acc = helper_205_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4497);
    acc = helper_205_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4498);
    acc = helper_205_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4499);
    acc = helper_205_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4500);
    acc = helper_205_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4501);
    acc = helper_205_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4502);
    acc = helper_205_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4503);
    acc = helper_205_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4504);
    acc = helper_205_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4505);
    acc = helper_205_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4506);
    acc = helper_205_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4507);
    acc = helper_205_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4508);
    acc = helper_205_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4509);
    acc = helper_205_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4510);
    acc = helper_205_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4511);
    acc = helper_205_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4512);
    acc = helper_205_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4513);
    acc = helper_205_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4514);
    acc = helper_205_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4515);
    acc = helper_205_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4516);
    acc = helper_205_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4517);
    acc = helper_205_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4518);
    acc = helper_205_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4519);
    acc = helper_205_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4520);
    acc
}

pub fn helper_205_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(205);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6355)
}

pub fn helper_205_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(206);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6356)
}

pub fn helper_205_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(207);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6357)
}

pub fn helper_205_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(208);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6358)
}

pub fn helper_205_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(209);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6359)
}

pub fn helper_205_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(210);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6360)
}

pub fn helper_205_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(211);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6361)
}

pub fn helper_205_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(212);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6362)
}

pub fn helper_205_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(213);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6363)
}

pub fn helper_205_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(214);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6364)
}

pub fn helper_205_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(215);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6365)
}

pub fn helper_205_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(216);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6366)
}

pub fn helper_205_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(217);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6367)
}

pub fn helper_205_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(218);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6368)
}

pub fn helper_205_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(219);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6369)
}

pub fn helper_205_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(220);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6370)
}

pub fn helper_205_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(221);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6371)
}

pub fn helper_205_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(222);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6372)
}

pub fn helper_205_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(223);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6373)
}

pub fn helper_205_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(224);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6374)
}

pub fn helper_205_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(225);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6375)
}

pub fn helper_205_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(226);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6376)
}

pub fn helper_205_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(227);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6377)
}

pub fn helper_205_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(228);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6378)
}

pub fn helper_205_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(229);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6379)
}

pub fn helper_205_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(230);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6380)
}

pub fn helper_205_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(231);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6381)
}

pub fn helper_205_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(232);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6382)
}

pub fn helper_205_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(233);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6383)
}

pub fn helper_205_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(234);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6384)
}

pub fn helper_205_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(235);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6385)
}

pub fn helper_205_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(236);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6386)
}

pub fn helper_205_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(237);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6387)
}

pub fn helper_205_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(238);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6388)
}

pub fn helper_205_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(239);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6389)
}

pub fn helper_205_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(240);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6390)
}
