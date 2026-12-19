pub fn mix_210(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(227);
    acc = helper_210_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4570);
    acc = helper_210_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4571);
    acc = helper_210_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4572);
    acc = helper_210_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4573);
    acc = helper_210_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4574);
    acc = helper_210_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4575);
    acc = helper_210_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4576);
    acc = helper_210_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4577);
    acc = helper_210_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4578);
    acc = helper_210_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4579);
    acc = helper_210_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4580);
    acc = helper_210_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4581);
    acc = helper_210_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4582);
    acc = helper_210_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4583);
    acc = helper_210_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4584);
    acc = helper_210_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4585);
    acc = helper_210_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4586);
    acc = helper_210_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4587);
    acc = helper_210_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4588);
    acc = helper_210_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4589);
    acc = helper_210_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4590);
    acc = helper_210_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4591);
    acc = helper_210_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4592);
    acc = helper_210_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4593);
    acc = helper_210_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4594);
    acc = helper_210_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4595);
    acc = helper_210_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4596);
    acc = helper_210_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4597);
    acc = helper_210_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4598);
    acc = helper_210_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4599);
    acc = helper_210_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4600);
    acc = helper_210_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4601);
    acc = helper_210_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4602);
    acc = helper_210_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4603);
    acc = helper_210_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4604);
    acc = helper_210_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4605);
    acc
}

pub fn helper_210_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(210);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6510)
}

pub fn helper_210_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(211);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6511)
}

pub fn helper_210_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(212);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6512)
}

pub fn helper_210_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(213);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6513)
}

pub fn helper_210_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(214);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6514)
}

pub fn helper_210_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(215);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6515)
}

pub fn helper_210_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(216);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6516)
}

pub fn helper_210_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(217);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6517)
}

pub fn helper_210_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(218);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6518)
}

pub fn helper_210_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(219);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6519)
}

pub fn helper_210_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(220);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6520)
}

pub fn helper_210_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(221);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6521)
}

pub fn helper_210_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(222);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6522)
}

pub fn helper_210_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(223);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6523)
}

pub fn helper_210_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(224);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6524)
}

pub fn helper_210_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(225);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6525)
}

pub fn helper_210_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(226);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6526)
}

pub fn helper_210_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(227);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6527)
}

pub fn helper_210_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(228);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6528)
}

pub fn helper_210_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(229);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6529)
}

pub fn helper_210_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(230);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6530)
}

pub fn helper_210_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(231);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6531)
}

pub fn helper_210_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(232);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6532)
}

pub fn helper_210_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(233);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6533)
}

pub fn helper_210_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(234);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6534)
}

pub fn helper_210_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(235);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6535)
}

pub fn helper_210_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(236);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6536)
}

pub fn helper_210_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(237);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6537)
}

pub fn helper_210_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(238);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6538)
}

pub fn helper_210_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(239);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6539)
}

pub fn helper_210_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(240);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6540)
}

pub fn helper_210_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(241);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6541)
}

pub fn helper_210_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(242);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6542)
}

pub fn helper_210_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(243);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6543)
}

pub fn helper_210_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(244);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6544)
}

pub fn helper_210_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(245);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6545)
}
