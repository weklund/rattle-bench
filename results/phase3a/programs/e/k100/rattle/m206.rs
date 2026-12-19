pub fn mix_206(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(223);
    acc = helper_206_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4502);
    acc = helper_206_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4503);
    acc = helper_206_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4504);
    acc = helper_206_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4505);
    acc = helper_206_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4506);
    acc = helper_206_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4507);
    acc = helper_206_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4508);
    acc = helper_206_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4509);
    acc = helper_206_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4510);
    acc = helper_206_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4511);
    acc = helper_206_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4512);
    acc = helper_206_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4513);
    acc = helper_206_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4514);
    acc = helper_206_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4515);
    acc = helper_206_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4516);
    acc = helper_206_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4517);
    acc = helper_206_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4518);
    acc = helper_206_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4519);
    acc = helper_206_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4520);
    acc = helper_206_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4521);
    acc = helper_206_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4522);
    acc = helper_206_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4523);
    acc = helper_206_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4524);
    acc = helper_206_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4525);
    acc = helper_206_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4526);
    acc = helper_206_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4527);
    acc = helper_206_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4528);
    acc = helper_206_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4529);
    acc = helper_206_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4530);
    acc = helper_206_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4531);
    acc = helper_206_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4532);
    acc = helper_206_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4533);
    acc = helper_206_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4534);
    acc = helper_206_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4535);
    acc = helper_206_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4536);
    acc = helper_206_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4537);
    acc
}

pub fn helper_206_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(206);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6386)
}

pub fn helper_206_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(207);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6387)
}

pub fn helper_206_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(208);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6388)
}

pub fn helper_206_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(209);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6389)
}

pub fn helper_206_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(210);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6390)
}

pub fn helper_206_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(211);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6391)
}

pub fn helper_206_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(212);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6392)
}

pub fn helper_206_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(213);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6393)
}

pub fn helper_206_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(214);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6394)
}

pub fn helper_206_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(215);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6395)
}

pub fn helper_206_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(216);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6396)
}

pub fn helper_206_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(217);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6397)
}

pub fn helper_206_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(218);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6398)
}

pub fn helper_206_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(219);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6399)
}

pub fn helper_206_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(220);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6400)
}

pub fn helper_206_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(221);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6401)
}

pub fn helper_206_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(222);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6402)
}

pub fn helper_206_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(223);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6403)
}

pub fn helper_206_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(224);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6404)
}

pub fn helper_206_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(225);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6405)
}

pub fn helper_206_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(226);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6406)
}

pub fn helper_206_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(227);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6407)
}

pub fn helper_206_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(228);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6408)
}

pub fn helper_206_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(229);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6409)
}

pub fn helper_206_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(230);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6410)
}

pub fn helper_206_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(231);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6411)
}

pub fn helper_206_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(232);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6412)
}

pub fn helper_206_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(233);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6413)
}

pub fn helper_206_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(234);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6414)
}

pub fn helper_206_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(235);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6415)
}

pub fn helper_206_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(236);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6416)
}

pub fn helper_206_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(237);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6417)
}

pub fn helper_206_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(238);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6418)
}

pub fn helper_206_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(239);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6419)
}

pub fn helper_206_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(240);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6420)
}

pub fn helper_206_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(241);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6421)
}
