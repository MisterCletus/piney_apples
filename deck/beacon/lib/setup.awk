# Summarize setup stalls and expensive per-tick task scopes; timings in us.
# world_total contains geometry, actor, and map scopes (do not sum them).
BEGIN { FS=OFS=","; n=split("scene_leave_us scene_route_us load_card_us disc_setup_us world_total_us area_geometry_us actor_load_us map_setup_us mode_build_us menu_task_us world_step_us", names, " "); }
NR==1 {
    for(i=1;i<=NF;i++) col[$i]=i
    printf "seconds,context,area_kind,menu_id,step_us"
    for(i=1;i<=n;i++) printf ",%s", names[i]
    printf "\n"
    next
}
("world_total_us" in col) {
    setup=0
    for(i=1;i<=9;i++) setup+=($(col[names[i]])+0)
    if(setup>0 || $(col["menu_task_us"])+0>=8000 || $(col["world_step_us"])+0>=16000) {
        printf "%.6f,%s,%s,%s,%s", $(col["start_us"])/1000000, $(col["context"]), $(col["area_kind"]), $(col["menu_id"]), $(col["step_us"])
        for(i=1;i<=n;i++) printf ",%s", $(col[names[i]])
        printf "\n"
    }
}
