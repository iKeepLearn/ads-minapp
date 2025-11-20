import {
    requestWithRetry
} from "../../utils/util"
Page({

    data: {

    },

    onShow() {
        this.getList()
    },


    async getList() {
        try {
            const {
                list
            } = await requestWithRetry('resource/history')
            this.setData({
                list
            })
        } catch (err) {
            console.log('get list err', err)
        }
    },
    
    viewDetail(e) {
        const id = e.currentTarget.dataset.id
        const url = `/pages/resource/index?id=${id}`
        wx.navigateTo({
            url,
        })
    },
})