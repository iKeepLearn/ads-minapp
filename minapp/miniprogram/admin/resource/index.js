import {
    request,
    isAdmin,
    requestWithRetry
} from '../../utils/util.js'
Page({
    data: {
        currentData: [],
        page: 0,
    },

    async onShow() {
        const canEnter = await isAdmin()
        if (canEnter) {
            this.getList()
        }
        this.setData({
            isAdmin: canEnter
        })
    },



    async getList() {
        const {
            list
        } = await requestWithRetry('resource/list', {

        }, "GET", true)
        this.setData({
            list
        })
    },

    add() {
        wx.navigateTo({
            url: '/admin/resource/add',
        })
    },

    deleteDoc(e) {
        const id = e.currentTarget.dataset.id
        wx.showModal({
            title: '删除提醒',
            content: '确认要删除该文档吗？',
            complete: (res) => {
                if (res.cancel) {

                }

                if (res.confirm) {
                    this.confirmDelete(id)
                }
            }
        })


    },

    async confirmDelete(id) {
        try {
            wx.showLoading({
                title: '删除中...',
                mask: true
            })
            await requestWithRetry('resource', {
                id
            }, 'DELETE')
            this.getList()
        } catch (err) {} finally {
            wx.hideLoading()
        }
    }
})