pub fn mix_214(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(231);
    acc = helper_214_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4638);
    acc = helper_214_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4639);
    acc = helper_214_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4640);
    acc = helper_214_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4641);
    acc = helper_214_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4642);
    acc = helper_214_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 4643);
    acc = helper_214_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 4644);
    acc = helper_214_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 4645);
    acc = helper_214_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 4646);
    acc = helper_214_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 4647);
    acc = helper_214_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 4648);
    acc = helper_214_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 4649);
    acc = helper_214_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 4650);
    acc = helper_214_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 4651);
    acc = helper_214_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 4652);
    acc = helper_214_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 4653);
    acc = helper_214_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 4654);
    acc = helper_214_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 4655);
    acc = helper_214_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 4656);
    acc = helper_214_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 4657);
    acc = helper_214_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 4658);
    acc = helper_214_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 4659);
    acc = helper_214_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 4660);
    acc = helper_214_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 4661);
    acc = helper_214_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 4662);
    acc = helper_214_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 4663);
    acc = helper_214_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 4664);
    acc = helper_214_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 4665);
    acc = helper_214_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 4666);
    acc = helper_214_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 4667);
    acc = helper_214_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 4668);
    acc = helper_214_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 4669);
    acc = helper_214_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 4670);
    acc = helper_214_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 4671);
    acc = helper_214_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 4672);
    acc = helper_214_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 4673);
    acc
}

pub fn helper_214_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(214);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6634)
}

pub fn helper_214_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(215);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6635)
}

pub fn helper_214_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(216);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6636)
}

pub fn helper_214_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(217);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6637)
}

pub fn helper_214_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(218);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6638)
}

pub fn helper_214_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(219);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6639)
}

pub fn helper_214_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(220);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6640)
}

pub fn helper_214_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(221);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6641)
}

pub fn helper_214_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(222);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6642)
}

pub fn helper_214_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(223);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6643)
}

pub fn helper_214_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(224);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6644)
}

pub fn helper_214_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(225);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6645)
}

pub fn helper_214_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(226);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6646)
}

pub fn helper_214_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(227);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6647)
}

pub fn helper_214_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(228);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6648)
}

pub fn helper_214_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(229);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6649)
}

pub fn helper_214_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(230);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6650)
}

pub fn helper_214_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(231);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6651)
}

pub fn helper_214_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(232);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6652)
}

pub fn helper_214_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(233);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6653)
}

pub fn helper_214_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(234);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6654)
}

pub fn helper_214_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(235);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 6655)
}

pub fn helper_214_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(236);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 6656)
}

pub fn helper_214_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(237);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 6657)
}

pub fn helper_214_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(238);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 6658)
}

pub fn helper_214_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(239);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 6659)
}

pub fn helper_214_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(240);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 6660)
}

pub fn helper_214_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(241);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 6661)
}

pub fn helper_214_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(242);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 6662)
}

pub fn helper_214_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(243);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 6663)
}

pub fn helper_214_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(244);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 6664)
}

pub fn helper_214_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(245);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 6665)
}

pub fn helper_214_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(246);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 6666)
}

pub fn helper_214_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(247);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 6667)
}

pub fn helper_214_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(248);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 6668)
}

pub fn helper_214_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(249);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 6669)
}
