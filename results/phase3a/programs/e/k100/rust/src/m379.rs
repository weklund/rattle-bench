pub fn mix_379(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(396);
    acc = helper_379_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7443);
    acc = helper_379_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7444);
    acc = helper_379_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7445);
    acc = helper_379_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7446);
    acc = helper_379_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7447);
    acc = helper_379_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7448);
    acc = helper_379_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7449);
    acc = helper_379_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7450);
    acc = helper_379_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7451);
    acc = helper_379_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7452);
    acc = helper_379_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7453);
    acc = helper_379_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7454);
    acc = helper_379_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7455);
    acc = helper_379_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7456);
    acc = helper_379_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7457);
    acc = helper_379_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7458);
    acc = helper_379_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7459);
    acc = helper_379_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7460);
    acc = helper_379_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7461);
    acc = helper_379_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7462);
    acc = helper_379_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7463);
    acc = helper_379_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7464);
    acc = helper_379_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7465);
    acc = helper_379_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7466);
    acc = helper_379_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7467);
    acc = helper_379_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7468);
    acc = helper_379_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7469);
    acc = helper_379_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7470);
    acc = helper_379_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7471);
    acc = helper_379_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7472);
    acc = helper_379_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7473);
    acc = helper_379_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7474);
    acc = helper_379_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7475);
    acc = helper_379_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7476);
    acc = helper_379_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7477);
    acc = helper_379_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7478);
    acc
}

pub fn helper_379_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(379);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11749)
}

pub fn helper_379_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(380);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11750)
}

pub fn helper_379_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(381);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11751)
}

pub fn helper_379_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(382);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11752)
}

pub fn helper_379_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(383);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11753)
}

pub fn helper_379_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(384);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11754)
}

pub fn helper_379_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(385);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11755)
}

pub fn helper_379_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(386);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11756)
}

pub fn helper_379_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(387);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11757)
}

pub fn helper_379_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(388);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11758)
}

pub fn helper_379_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(389);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11759)
}

pub fn helper_379_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(390);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11760)
}

pub fn helper_379_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(391);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11761)
}

pub fn helper_379_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(392);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11762)
}

pub fn helper_379_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(393);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11763)
}

pub fn helper_379_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(394);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11764)
}

pub fn helper_379_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(395);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11765)
}

pub fn helper_379_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(396);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11766)
}

pub fn helper_379_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(397);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11767)
}

pub fn helper_379_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(398);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11768)
}

pub fn helper_379_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(399);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11769)
}

pub fn helper_379_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(400);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11770)
}

pub fn helper_379_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(401);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11771)
}

pub fn helper_379_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(402);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11772)
}

pub fn helper_379_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(403);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11773)
}

pub fn helper_379_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(404);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11774)
}

pub fn helper_379_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(405);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11775)
}

pub fn helper_379_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(406);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11776)
}

pub fn helper_379_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(407);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11777)
}

pub fn helper_379_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(408);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11778)
}

pub fn helper_379_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(409);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11779)
}

pub fn helper_379_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(410);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11780)
}

pub fn helper_379_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(411);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11781)
}

pub fn helper_379_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(412);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11782)
}

pub fn helper_379_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(413);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11783)
}

pub fn helper_379_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(414);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11784)
}
