use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Pair(pub u32, pub u32);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MergeRule {
    pub pair: Pair,
    pub new_id: u32,
}

pub fn replace_pair(ids: &[u32], pair: (u32, u32), new_id: u32) -> Vec<u32>{
    let mut new_vector = vec![];
    let mut fptr = 0;

    while fptr < ids.len(){
        if fptr + 1 < ids.len() && (ids[fptr], ids[fptr+1]) == pair {
            new_vector.push(new_id);
            fptr += 2;
        }else{
            new_vector.push(ids[fptr]);
            fptr += 1;
        }
    }
    new_vector
}
