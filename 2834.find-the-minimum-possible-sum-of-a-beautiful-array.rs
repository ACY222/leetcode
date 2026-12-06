// @leet start
impl Solution {
    pub fn minimum_possible_sum(n: i32, target: i32) -> i32 {
        if n == 1 {
            return 1;
        }

        let target = target as i64;
        let n = n as i64;
        const MOD: i64 = 1_000_000_007;
        let max1 = (target / 2).min(n);
        let fst =  (1 + max1) * max1 / 2 % MOD;
        if max1 >= n {
            return fst as i32;
        }

        let snd = (2 * target - 1 + n - max1) * (n - max1) / 2 % MOD;
        ((fst + snd) % MOD) as i32
    }
}
// @leet end
