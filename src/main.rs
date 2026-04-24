mod stats;

use anyhow::Result;
use questdb::ingress::{Buffer, Sender};
use std::env;
use std::time::Duration;
use stats::StatsContext;

#[tokio::main]
async fn main() -> Result<()> {
    let proc_dir = env::var("PROC_DIR").unwrap_or_else(|_| "/proc".to_string());
    let questdb_host = env::var("QUESTDB_HOST").unwrap_or_else(|_| "localhost".to_string());
    let questdb_port = env::var("QUESTDB_PORT").unwrap_or_else(|_| "9009".to_string());
    
    let conf_str = format!("tcp::addr={}:{};", questdb_host, questdb_port);
    
    println!("Connecting to QuestDB at {}", conf_str);
    let mut sender = match Sender::from_conf(&conf_str) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to connect to QuestDB: {:?}", e);
            std::process::exit(1);
        }
    };
    
    let mut buffer = Buffer::new(questdb::ingress::ProtocolVersion::V1);
    let mut ctx = StatsContext::new(proc_dir);
    
    // Read first time to populate previous values for deltas
    let _ = ctx.read_cpu_deltas().await;
    let _ = ctx.read_disk_deltas().await;
    
    println!("Starting stats polling every 100ms...");
    let mut interval = tokio::time::interval(Duration::from_millis(100));
    let mut tick_count = 0;
    
    loop {
        interval.tick().await;
        
        // 1. CPU Deltas
        match ctx.read_cpu_deltas().await {
            Ok(cpu_deltas) => {
                for (core, stat) in cpu_deltas {
                    if let Err(e) = buffer
                        .table("cpu_stats")
                        .unwrap()
                        .symbol("core", &core)
                        .unwrap()
                        .column_i64("user", stat.user as i64)
                        .unwrap()
                        .column_i64("system", stat.system as i64)
                        .unwrap()
                        .column_i64("idle", stat.idle as i64)
                        .unwrap()
                        .at_now() 
                    {
                        eprintln!("Buffer error (cpu): {}", e);
                    }
                }
            }
            Err(e) => eprintln!("Failed to read CPU stats: {}", e),
        }
        
        // 2. Memory Stats
        match ctx.read_mem_stats().await {
            Ok((total, available)) => {
                if let Err(e) = buffer
                    .table("mem_stats")
                    .unwrap()
                    .column_i64("total", total as i64)
                    .unwrap()
                    .column_i64("available", available as i64)
                    .unwrap()
                    .at_now()
                {
                    eprintln!("Buffer error (mem): {}", e);
                }
            }
            Err(e) => eprintln!("Failed to read memory stats: {}", e),
        }
        
        // 3. Disk Deltas
        match ctx.read_disk_deltas().await {
            Ok(disk_deltas) => {
                for (disk, stat) in disk_deltas {
                    if let Err(e) = buffer
                        .table("disk_stats")
                        .unwrap()
                        .symbol("disk", &disk)
                        .unwrap()
                        .column_i64("sectors_read", stat.sectors_read as i64)
                        .unwrap()
                        .column_i64("sectors_written", stat.sectors_written as i64)
                        .unwrap()
                        .at_now()
                    {
                        eprintln!("Buffer error (disk): {}", e);
                    }
                }
            }
            Err(e) => eprintln!("Failed to read disk stats: {}", e),
        }
        
        // 4. Batch and Flush the buffer
        // We accumulate writes in the buffer and flush every 10 ticks (1 second)
        // to batch writes for better throughput.
        tick_count += 1;
        if tick_count >= 10 {
            if let Err(e) = tokio::task::block_in_place(|| sender.flush(&mut buffer)) {
                eprintln!("Failed to flush to QuestDB: {}", e);
            }
            tick_count = 0;
        }
    }
}
