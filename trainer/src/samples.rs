pub struct Sample {
    pub planes: Vec<f32>,    // has length of C * size^2
    pub policy: usize, // from 0 to Size^2 is move, if size^2 pass
    pub value: f32,          
}

pub struct Samples {
    pub array: Vec<Sample>,         
}

impl Default for Samples{
    fn default() -> Self{
        Self{
            array: Vec::new(),
        }
    }
}

impl Samples{ 
    

    pub fn put(&mut self,sample:Sample) { 
        self.array.push(sample); 
    }
}