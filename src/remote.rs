use anyhow::Result;

pub fn search(programs: &[String]) -> Result<()> {
    println!("This is search! I receive {:?}", programs);
    Ok(())
}

pub fn import_remote(programs: &[String]) -> Result<()> {
    println!("This is import remote! I receive {:?}", programs);
    Ok(())
}
