// @leet start
impl Solution {
    pub fn can_make_subsequence(str1: String, str2: String) -> bool {
        let bytes1 = str1.into_bytes();
        let bytes2 = str2.into_bytes();

        let mut i = 0;
        let mut j = 0;

        while i < bytes1.len() && j < bytes2.len() {
            if bytes1[i] == bytes2[j]
                || bytes1[i] + 1 == bytes2[j]
                || bytes1[i] - 25 == bytes2[j] {
                j += 1;
            }
            i += 1;
        }

        j == bytes2.len()
    }
}
// @leet end
