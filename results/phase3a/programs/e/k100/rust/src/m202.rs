pub fn mix_202(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(219);
    acc = helper_202_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4434);
    acc = helper_202_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4435);
    acc = helper_202_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4436);
    acc = helper_202_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4437);
    acc = helper_202_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4438);
    acc = helper_202_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4439);
    acc = helper_202_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4440);
    acc = helper_202_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4441);
    acc = helper_202_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4442);
    acc = helper_202_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4443);
    acc = helper_202_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4444);
    acc = helper_202_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4445);
    acc = helper_202_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4446);
    acc = helper_202_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4447);
    acc = helper_202_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4448);
    acc = helper_202_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4449);
    acc = helper_202_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4450);
    acc = helper_202_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4451);
    acc = helper_202_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4452);
    acc = helper_202_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4453);
    acc = helper_202_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4454);
    acc = helper_202_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4455);
    acc = helper_202_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4456);
    acc = helper_202_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4457);
    acc = helper_202_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4458);
    acc = helper_202_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4459);
    acc = helper_202_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4460);
    acc = helper_202_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4461);
    acc = helper_202_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4462);
    acc = helper_202_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4463);
    acc = helper_202_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4464);
    acc = helper_202_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4465);
    acc = helper_202_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4466);
    acc = helper_202_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4467);
    acc = helper_202_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4468);
    acc = helper_202_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4469);
    acc
}

pub fn helper_202_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(202);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6262)
}

pub fn helper_202_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(203);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6263)
}

pub fn helper_202_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(204);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6264)
}

pub fn helper_202_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(205);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6265)
}

pub fn helper_202_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(206);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6266)
}

pub fn helper_202_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(207);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6267)
}

pub fn helper_202_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(208);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6268)
}

pub fn helper_202_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(209);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6269)
}

pub fn helper_202_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(210);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6270)
}

pub fn helper_202_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(211);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6271)
}

pub fn helper_202_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(212);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6272)
}

pub fn helper_202_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(213);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6273)
}

pub fn helper_202_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(214);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6274)
}

pub fn helper_202_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(215);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6275)
}

pub fn helper_202_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(216);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6276)
}

pub fn helper_202_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(217);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6277)
}

pub fn helper_202_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(218);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6278)
}

pub fn helper_202_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(219);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6279)
}

pub fn helper_202_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(220);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6280)
}

pub fn helper_202_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(221);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6281)
}

pub fn helper_202_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(222);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6282)
}

pub fn helper_202_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(223);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6283)
}

pub fn helper_202_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(224);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6284)
}

pub fn helper_202_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(225);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6285)
}

pub fn helper_202_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(226);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6286)
}

pub fn helper_202_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(227);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6287)
}

pub fn helper_202_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(228);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6288)
}

pub fn helper_202_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(229);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6289)
}

pub fn helper_202_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(230);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6290)
}

pub fn helper_202_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(231);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6291)
}

pub fn helper_202_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(232);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6292)
}

pub fn helper_202_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(233);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6293)
}

pub fn helper_202_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(234);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6294)
}

pub fn helper_202_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(235);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6295)
}

pub fn helper_202_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(236);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6296)
}

pub fn helper_202_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(237);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6297)
}
